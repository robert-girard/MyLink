use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "
            CREATE TABLE accounts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                role TEXT NOT NULL CHECK(role IN ('root','admin','sender')),
                password_hash TEXT NOT NULL,
                temporary INTEGER NOT NULL CHECK(temporary IN (0,1)),
                CHECK(role != 'root' OR temporary = 0)
            );
            CREATE UNIQUE INDEX single_root ON accounts(role) WHERE role = 'root';
            CREATE TABLE sessions (
                digest TEXT PRIMARY KEY NOT NULL,
                account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                expires_ms INTEGER NOT NULL
            );
            CREATE INDEX account_sessions ON sessions(account_id);
            CREATE INDEX session_expiry ON sessions(expires_ms);
            CREATE TABLE password_delays (
                scope TEXT NOT NULL,
                ip TEXT NOT NULL,
                subject TEXT NOT NULL,
                seconds INTEGER NOT NULL CHECK(seconds BETWEEN 1 AND 3600),
                deadline_ms INTEGER NOT NULL,
                PRIMARY KEY(scope,ip,subject)
            );
        ",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "DROP TABLE password_delays; DROP TABLE sessions; DROP TABLE accounts;",
            )
            .await?;
        Ok(())
    }
}
