use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // IDs are historical snapshots. Deleting an account must not delete its audit history.
        manager.get_connection().execute_unprepared("
            CREATE TABLE audit_events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                time_ms INTEGER NOT NULL,
                actor_id INTEGER,
                actor_role TEXT NOT NULL CHECK(actor_role IN ('operator','anonymous','sender','admin','root')),
                action TEXT NOT NULL,
                target TEXT NOT NULL,
                result TEXT NOT NULL CHECK(result IN ('success','denied')),
                previous_days INTEGER,
                new_days INTEGER
            );
            CREATE INDEX audit_expiry ON audit_events(time_ms);
            CREATE TABLE audit_policy (
                id INTEGER PRIMARY KEY CHECK(id = 1),
                days INTEGER NOT NULL CHECK(days BETWEEN 1 AND 4294967295)
            );
            INSERT INTO audit_policy VALUES(1,90);
        ").await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE audit_policy; DROP TABLE audit_events;")
            .await?;
        Ok(())
    }
}
