use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "CREATE TABLE share_unlocks (
                share_id TEXT NOT NULL REFERENCES shares(share_id) ON DELETE CASCADE,
                digest TEXT NOT NULL,
                PRIMARY KEY (share_id,digest)
            );
            CREATE INDEX profile_unlocks ON share_unlocks(digest);",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE share_unlocks;")
            .await?;
        Ok(())
    }
}
