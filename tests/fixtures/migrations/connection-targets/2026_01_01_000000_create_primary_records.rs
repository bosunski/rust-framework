use laravel::db::MigrationPlan;

pub fn migrate(plan: &mut MigrationPlan<'_>) -> laravel::Result<()> {
    plan.create("primary_records", |table| {
        table.id();
    })
}
