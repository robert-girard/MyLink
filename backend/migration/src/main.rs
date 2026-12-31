use sea_orm_migration::cli;

#[tokio::main]
async fn main() {
    cli::run_cli(mylink_migration::Migrator).await;
}
