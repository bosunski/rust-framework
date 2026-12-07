use std::{fmt, sync::Arc};

use futures_util::future::BoxFuture;

use super::{DatabaseError, DriverResult, DriverRow, LastInsertId, sqlite_values::SqliteRow};

pub use super::sqlite_values::SqliteCell;

/// One prepared statement for an external SQLite binding.
#[derive(Debug)]
pub struct SqliteStatement {
    /// The SQL text with positional placeholders.
    pub sql: String,
    /// Values for the placeholders in statement order.
    pub bindings: Vec<SqliteCell>,
}

/// Rows and write metadata returned by an external SQLite binding.
#[derive(Debug, Default)]
pub struct SqliteResponse {
    /// Column names, in the same order as the cells in each row.
    pub columns: Vec<String>,
    /// Rows in the same column order as the projection.
    pub rows: Vec<Vec<SqliteCell>>,
    /// The number of rows changed by a write.
    pub rows_affected: u64,
    /// The last inserted row ID, when reported by the host.
    pub last_insert_id: Option<i64>,
}

impl SqliteResponse {
    pub(super) fn into_results(self) -> Result<(Vec<DriverRow>, DriverResult), DatabaseError> {
        let columns: Arc<[String]> = self.columns.into();
        let rows = self
            .rows
            .into_iter()
            .map(|values| {
                if values.len() != columns.len() {
                    return Err(DatabaseError::Protocol(
                        "SQLite binding returned a mismatched column count".into(),
                    ));
                }
                Ok(DriverRow::Sqlite(SqliteRow {
                    columns: Arc::clone(&columns),
                    values,
                }))
            })
            .collect::<Result<_, _>>()?;

        Ok((
            rows,
            DriverResult {
                rows_affected: self.rows_affected,
                last_insert_id: self.last_insert_id.map(LastInsertId::Signed),
            },
        ))
    }
}

/// SQLite storage provided by the application host.
///
/// Each call sends a complete statement or atomic batch. Laravel does not hold a
/// SQL transaction open across calls to an external binding.
pub trait SqliteBinding: Send + Sync + 'static {
    /// Returns projected column names without mutating the database.
    fn columns(&self, _sql: &str) -> BoxFuture<'_, Result<Vec<String>, DatabaseError>> {
        Box::pin(async {
            Err(DatabaseError::Protocol(
                "this SQLite binding cannot describe a prepared query".into(),
            ))
        })
    }

    /// Execute a statement and return its write metadata.
    fn execute(&self, statement: SqliteStatement) -> BoxFuture<'_, Result<SqliteResponse, DatabaseError>>;

    /// Execute a statement and return its rows in projection order.
    fn query(&self, statement: SqliteStatement) -> BoxFuture<'_, Result<SqliteResponse, DatabaseError>> {
        self.execute(statement)
    }

    /// Commit all statements together, or commit none of them on failure.
    fn batch(&self, statements: Vec<SqliteStatement>) -> BoxFuture<'_, Result<(), DatabaseError>>;
}

#[derive(Clone)]
pub(crate) struct ExternalSqlite(pub(crate) Arc<dyn SqliteBinding>);

impl fmt::Debug for ExternalSqlite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExternalSqlite").finish_non_exhaustive()
    }
}
