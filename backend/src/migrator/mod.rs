use sea_orm_migration::prelude::*;

mod m20251120_000001_create_policy_table;
mod m20251120_000002_create_invoice_table;
mod m20251120_000003_create_payment_table;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20251120_000001_create_policy_table::Migration),
            Box::new(m20251120_000002_create_invoice_table::Migration),
            Box::new(m20251120_000003_create_payment_table::Migration),
        ]
    }
}
