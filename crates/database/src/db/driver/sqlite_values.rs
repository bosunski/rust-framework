use std::{fmt, sync::Arc};

use jiff::{
    Timestamp,
    civil::{Date, DateTime, Time},
};
use uuid::Uuid;

use crate::{db::Value, numeric::Decimal};

use super::DatabaseError;

pub(super) fn encode_params(params: &[Value<'static>], time_precision: u8) -> Result<Vec<SqliteCell>, DatabaseError> {
    let mut out = Vec::with_capacity(params.len());
    for value in params {
        if value.is_null() {
            out.push(SqliteCell::Null);
            continue;
        }
        let param = match value {
            Value::Boolean(Some(b)) => SqliteCell::Integer(i64::from(*b)),
            Value::SmallInteger(Some(n)) => SqliteCell::Integer(i64::from(*n)),
            Value::Integer(Some(n)) => SqliteCell::Integer(i64::from(*n)),
            Value::BigInteger(Some(n)) => SqliteCell::Integer(*n),
            Value::UnsignedInteger(Some(n)) => {
                let signed = i64::try_from(*n)
                    .map_err(|_| DatabaseError::Encode(format!("unsigned integer {n} exceeds i64::MAX")))?;
                SqliteCell::Integer(signed)
            }
            Value::Real(Some(v)) => SqliteCell::Real(f64::from(*v)),
            Value::Double(Some(v)) => SqliteCell::Real(*v),
            Value::Text(Some(text)) => SqliteCell::Text(text.clone().into_owned()),
            Value::Binary(Some(bytes)) => SqliteCell::Blob(bytes.clone().into_owned()),
            Value::Date(Some(date)) => SqliteCell::Text(crate::db::temporal::sqlite::date(*date)),
            Value::Time(Some(time)) => SqliteCell::Text(crate::db::temporal::sqlite::time(*time, time_precision)),
            Value::DateTime(Some(dt)) => SqliteCell::Text(crate::db::temporal::sqlite::datetime(*dt, time_precision)),
            Value::Timestamp(Some(ts)) => SqliteCell::Text(crate::db::temporal::sqlite::timestamp(*ts, time_precision)),
            Value::Decimal(Some(decimal)) => SqliteCell::Text(decimal.to_string()),
            Value::Json(Some(encoded)) => {
                let payload = encoded
                    .0
                    .as_ref()
                    .map_err(|error| DatabaseError::Encode(error.to_string()))?;
                SqliteCell::Text(payload.to_json_string())
            }
            Value::Uuid(Some(uuid)) => SqliteCell::Text(uuid.to_string()),
            Value::Ulid(Some(ulid)) => SqliteCell::Text(ulid.to_string()),
            Value::Vector(Some(_)) => {
                return Err(DatabaseError::Encode("SQLite doesn't support vector bindings".into()));
            }
            _ => unreachable!("null values handled above"),
        };
        out.push(param);
    }
    Ok(out)
}

/// A value encoded with SQLite storage semantics.
#[derive(Clone, Debug)]
pub enum SqliteCell {
    Null,
    Integer(i64),
    Real(f64),
    Text(String),
    Blob(Vec<u8>),
}

#[derive(Clone)]
pub(crate) struct SqliteRow {
    pub(super) columns: Arc<[String]>,
    pub(super) values: Vec<SqliteCell>,
}

impl fmt::Debug for SqliteRow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SqliteRow")
            .field("columns", &self.columns)
            .finish_non_exhaustive()
    }
}

impl SqliteRow {
    pub(crate) fn len(&self) -> usize {
        self.values.len()
    }

    pub(crate) fn column_names(&self) -> Vec<&str> {
        self.columns.iter().map(String::as_str).collect()
    }

    pub(crate) fn column_index(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|c| c == name)
    }

    pub(crate) fn is_null(&self, index: usize) -> Result<bool, DatabaseError> {
        match self.values.get(index) {
            Some(SqliteCell::Null) => Ok(true),
            Some(_) => Ok(false),
            None => Err(DatabaseError::ColumnNotFound(index.to_string())),
        }
    }

    pub(crate) fn cell(&self, index: usize) -> crate::Result<&SqliteCell> {
        match self.values.get(index) {
            Some(SqliteCell::Null) => Err(crate::error::fail("unexpected null value")),
            Some(cell) => Ok(cell),
            None => Err(DatabaseError::ColumnNotFound(index.to_string()).into()),
        }
    }

    pub(crate) fn raw_column(&self, index: usize) -> crate::Result<crate::db::RawColumn<'_>> {
        let (type_name, bytes) = match self.cell(index)? {
            SqliteCell::Text(text) => ("text", text.as_bytes()),
            SqliteCell::Blob(bytes) => ("blob", bytes.as_slice()),
            other => return Err(sqlite_type_mismatch("RawColumn", other)),
        };

        Ok(crate::db::RawColumn { type_name, bytes })
    }

    pub(crate) fn decode_bool(&self, index: usize) -> crate::Result<bool> {
        match self.cell(index)? {
            SqliteCell::Integer(n) => Ok(*n != 0),
            other => Err(sqlite_type_mismatch("bool", other)),
        }
    }

    pub(crate) fn decode_i64(&self, index: usize) -> crate::Result<i64> {
        match self.cell(index)? {
            SqliteCell::Integer(n) => Ok(*n),
            other => Err(sqlite_type_mismatch("i64", other)),
        }
    }

    pub(crate) fn decode_f32(&self, index: usize) -> crate::Result<f32> {
        match self.cell(index)? {
            SqliteCell::Real(v) => Ok(*v as f32),
            SqliteCell::Integer(n) => Ok(*n as f32),
            other => Err(sqlite_type_mismatch("f32", other)),
        }
    }

    pub(crate) fn decode_f64(&self, index: usize) -> crate::Result<f64> {
        match self.cell(index)? {
            SqliteCell::Real(v) => Ok(*v),
            SqliteCell::Integer(n) => Ok(*n as f64),
            other => Err(sqlite_type_mismatch("f64", other)),
        }
    }

    pub(crate) fn decode_string(&self, index: usize) -> crate::Result<String> {
        match self.cell(index)? {
            SqliteCell::Text(text) => Ok(text.clone()),
            other => Err(sqlite_type_mismatch("String", other)),
        }
    }

    pub(crate) fn decode_bytes(&self, index: usize) -> crate::Result<Vec<u8>> {
        match self.cell(index)? {
            SqliteCell::Blob(bytes) => Ok(bytes.clone()),
            SqliteCell::Text(text) => Ok(text.as_bytes().to_vec()),
            other => Err(sqlite_type_mismatch("Vec<u8>", other)),
        }
    }

    pub(crate) fn decode_json<T: serde::de::DeserializeOwned>(&self, index: usize) -> crate::Result<T> {
        match self.cell(index)? {
            SqliteCell::Text(text) => Ok(serde_json::from_str(text)?),
            SqliteCell::Blob(bytes) => Ok(serde_json::from_slice(bytes)?),
            other => Err(sqlite_type_mismatch("Json", other)),
        }
    }

    pub(crate) fn decode_uuid(&self, index: usize) -> crate::Result<Uuid> {
        Ok(self.decode_string(index)?.parse()?)
    }

    pub(crate) fn decode_decimal(&self, index: usize) -> crate::Result<Decimal> {
        match self.cell(index)? {
            SqliteCell::Integer(n) => Ok((*n).into()),
            // A `decimal` column has numeric affinity, so SQLite stores a fraction as a float.
            // Rounding to 15 significant digits strips SQL float noise regardless of SQLite version.
            SqliteCell::Real(v) => Ok(format!("{v:.14e}").parse::<Decimal>()?.normalized()),
            SqliteCell::Text(text) => Ok(text.parse()?),
            other => Err(sqlite_type_mismatch("Decimal", other)),
        }
    }

    pub(crate) fn decode_date(&self, index: usize) -> crate::Result<Date> {
        crate::db::temporal::sqlite::decode_date(self, index)
    }

    pub(crate) fn decode_time(&self, index: usize) -> crate::Result<Time> {
        crate::db::temporal::sqlite::decode_time(self, index)
    }

    pub(crate) fn decode_datetime(&self, index: usize) -> crate::Result<DateTime> {
        crate::db::temporal::sqlite::decode_datetime(self, index)
    }

    pub(crate) fn decode_timestamp(&self, index: usize) -> crate::Result<Timestamp> {
        crate::db::temporal::sqlite::decode_timestamp(self, index)
    }

    pub(crate) fn value(&self, index: usize) -> crate::Result<Value<'static>> {
        match self.values.get(index) {
            Some(SqliteCell::Null) => Ok(Value::Text(None)),
            Some(SqliteCell::Integer(n)) => Ok((*n).into()),
            Some(SqliteCell::Real(v)) => Ok((*v).into()),
            Some(SqliteCell::Text(text)) => Ok(text.clone().into()),
            Some(SqliteCell::Blob(bytes)) => Ok(bytes.clone().into()),
            None => Err(DatabaseError::ColumnNotFound(index.to_string()).into()),
        }
    }
}

fn sqlite_type_mismatch(expected: &str, actual: &SqliteCell) -> crate::Error {
    let kind = match actual {
        SqliteCell::Null => "NULL",
        SqliteCell::Integer(_) => "INTEGER",
        SqliteCell::Real(_) => "REAL",
        SqliteCell::Text(_) => "TEXT",
        SqliteCell::Blob(_) => "BLOB",
    };
    crate::error::fail(format!(
        "mismatched types; Rust type `{expected}` is not compatible with SQLite type `{kind}`"
    ))
}
