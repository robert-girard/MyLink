use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.get_connection().execute_unprepared("
            ALTER TABLE audit_events ADD COLUMN previous_value INTEGER;
            ALTER TABLE audit_events ADD COLUMN new_value INTEGER;

            CREATE TABLE storage_settings (
                id INTEGER PRIMARY KEY CHECK(id=1),
                global_slots INTEGER NOT NULL,
                sender_slots INTEGER NOT NULL,
                file_bytes INTEGER NOT NULL,
                total_bytes INTEGER NOT NULL,
                retries INTEGER NOT NULL,
                interruption_seconds INTEGER NOT NULL,
                lifetime_seconds INTEGER NOT NULL,
                cooldown_seconds INTEGER NOT NULL,
                cooldown_key BLOB NOT NULL
            );
            INSERT INTO storage_settings VALUES(1,10,3,3000000000,10000000000,3,600,86400,900,randomblob(32));

            -- Every byte has an owner before open(). Unreferenced objects are the deletion queue.
            CREATE TABLE objects (
                object_id TEXT PRIMARY KEY NOT NULL CHECK(length(object_id)=64 AND object_id NOT GLOB '*[^0-9a-f]*'),
                bytes INTEGER NOT NULL CHECK(bytes>=0),
                share_id TEXT UNIQUE
            );
            CREATE TABLE reservations (
                upload_id TEXT PRIMARY KEY NOT NULL,
                object_id TEXT NOT NULL UNIQUE REFERENCES objects,
                sender_id INTEGER NOT NULL REFERENCES accounts,
                file_name TEXT NOT NULL,
                password_hash TEXT,
                reference TEXT,
                lifetime_seconds INTEGER NOT NULL,
                start_by_ms INTEGER
            );
            CREATE INDEX pending_uploads ON reservations(start_by_ms);

            -- Sender IDs survive account removal. No file or route fields survive here.
            CREATE TABLE share_records (
                share_id TEXT PRIMARY KEY NOT NULL,
                sender_id INTEGER NOT NULL,
                reference TEXT,
                available_ms INTEGER NOT NULL,
                last_full_ms INTEGER,
                removed_ms INTEGER,
                cause TEXT CHECK(cause IN ('canceled','expired','retry_deadline','retry_limit')),
                CHECK((removed_ms IS NULL) = (cause IS NULL))
            );
            CREATE INDEX history_expiry ON share_records(removed_ms);
            CREATE TABLE shares (
                share_id TEXT PRIMARY KEY NOT NULL REFERENCES share_records,
                object_id TEXT NOT NULL UNIQUE REFERENCES objects,
                route TEXT NOT NULL UNIQUE,
                file_name TEXT NOT NULL,
                password_hash TEXT,
                expires_ms INTEGER NOT NULL,
                retries INTEGER NOT NULL,
                interruption_seconds INTEGER NOT NULL
            );
            CREATE INDEX share_expiry ON shares(expires_ms);
            CREATE TABLE cooldowns (
                digest BLOB PRIMARY KEY NOT NULL,
                until_ms INTEGER NOT NULL
            );
            CREATE INDEX cooldown_expiry ON cooldowns(until_ms);
        ").await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "
            DROP TABLE cooldowns; DROP TABLE shares; DROP TABLE share_records;
            DROP TABLE reservations; DROP TABLE objects; DROP TABLE storage_settings;
            ALTER TABLE audit_events DROP COLUMN previous_value;
            ALTER TABLE audit_events DROP COLUMN new_value;
        ",
            )
            .await?;
        Ok(())
    }
}
