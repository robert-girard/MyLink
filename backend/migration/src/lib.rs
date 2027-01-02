mod m20261231_000001_identity;
mod m20261231_000002_audit;
mod m20270101_000003_storage;
mod m20270102_000004_unlocks;
use sea_orm_migration::prelude::*;

pub use sea_orm_migration::prelude::MigratorTrait;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261231_000001_identity::Migration),
            Box::new(m20261231_000002_audit::Migration),
            Box::new(m20270101_000003_storage::Migration),
            Box::new(m20270102_000004_unlocks::Migration),
        ]
    }
}
