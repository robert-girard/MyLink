# MyLink database migrations

Add schema changes as new SeaORM migration modules and register them in `src/lib.rs`. The backend applies all pending migrations before it starts serving HTTP. The `mylink-migration` binary is available for operators who need to inspect migration status or apply migrations as a separate deployment step.

Do not edit migrations that have been applied to an installation. Add a new migration to change an existing schema.
