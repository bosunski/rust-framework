use laravel::db::MigrationPlan;

#[laravel::db::migration(connection = "reporting")]
pub fn migrate(plan: &mut MigrationPlan<'_>) -> laravel::Result<()> {
    plan.create("reports", |table| {
        table.id();
    })
}
