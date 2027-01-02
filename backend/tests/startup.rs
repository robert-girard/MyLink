use std::{
    sync::{Arc, Mutex},
    time::{Duration, SystemTime},
};

use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    Router,
};
use backend::AppState;
use mylink_migration::{Migrator, MigratorTrait};
use sea_orm::ConnectionTrait;
use tempfile::{tempdir, TempDir};
use tower::ServiceExt;

async fn start(root: &TempDir) -> AppState {
    let db = root.path().join("db/mylink.db");
    AppState::initialize(
        &format!("sqlite://{}?mode=rwc", db.display()),
        root.path().join("files"),
        SystemTime::now,
    )
    .await
    .unwrap()
}

async fn get(app: &Router, uri: &str, expected: StatusCode) -> String {
    let request = Request::get(uri)
        .extension(axum::extract::ConnectInfo(
            "127.0.0.1:1234".parse::<std::net::SocketAddr>().unwrap(),
        ))
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), expected, "{uri}");
    let body = to_bytes(response.into_body(), 4096).await.unwrap();
    String::from_utf8(body.to_vec()).unwrap()
}

#[tokio::test]
async fn startup_migrates_before_health_check_and_preserves_data_on_restart() {
    let root = tempdir().unwrap();
    for fresh in [true, false] {
        let state = start(&root).await;
        let db = &state.database;
        // Query directly first. Some SeaORM status helpers create the registry themselves.
        db.execute_unprepared("SELECT version FROM seaql_migrations")
            .await
            .unwrap();
        assert!(Migrator::get_pending_migrations_read_only(db)
            .await
            .unwrap()
            .is_empty());
        if fresh {
            db.execute_unprepared("CREATE TABLE startup_probe (id INTEGER PRIMARY KEY)")
                .await
                .unwrap();
            std::fs::write(state.files.join("probe"), "private").unwrap();
        } else {
            db.execute_unprepared("SELECT id FROM startup_probe")
                .await
                .unwrap();
            assert_eq!(
                std::fs::read_to_string(state.files.join("probe")).unwrap(),
                "private"
            );
        }
        let app = state.clone().router(root.path().join("public"));
        assert_eq!(
            get(&app, "/api/health", StatusCode::OK).await,
            r#"{"status":"ok","database":"ok"}"#
        );
        get(&app, "/files/probe", StatusCode::NOT_FOUND).await;
        drop(app);
        state.database.close().await.unwrap();
    }
}

#[tokio::test]
async fn migration_errors_block_restart() {
    let root = tempdir().unwrap();
    let state = start(&root).await;
    state
        .database
        .execute_unprepared(
            "INSERT INTO seaql_migrations (version, applied_at) VALUES ('unknown', 1)",
        )
        .await
        .unwrap();
    state.database.close().await.unwrap();

    let url = format!("sqlite://{}/db/mylink.db?mode=rw", root.path().display());
    assert!(
        AppState::initialize(&url, root.path().join("files"), SystemTime::now)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn health_reports_an_unavailable_database() {
    let root = tempdir().unwrap();
    let state = start(&root).await;
    let app = state.clone().router(root.path().join("public"));
    state.database.close().await.unwrap();
    assert_eq!(
        get(&app, "/api/health", StatusCode::SERVICE_UNAVAILABLE).await,
        r#"{"status":"error","database":"unavailable"}"#
    );
}

#[tokio::test]
async fn all_state_clones_use_the_scenario_clock() {
    let root = tempdir().unwrap();
    let time = Arc::new(Mutex::new(SystemTime::UNIX_EPOCH));
    let clock = time.clone();
    let state = AppState::initialize("sqlite::memory:", root.path().join("files"), move || {
        *clock.lock().unwrap()
    })
    .await
    .unwrap();
    let other = state.clone();
    let start = state.now();
    *time.lock().unwrap() += Duration::from_secs(60);
    assert_eq!(other.now(), start + Duration::from_secs(60));
    assert_eq!(state.now(), other.now());
}

#[tokio::test]
async fn root_is_unique_persistent_and_recoverable() {
    use backend::identity::Error;
    use sea_orm::{DbBackend, Statement};
    let root = tempdir().unwrap();
    let state = start(&root).await;
    let password = "synthetic test password";
    assert!(!state.has_root().await.unwrap());
    assert_eq!(
        state.init_root("root", "short".into()).await,
        Err(Error::Invalid)
    );
    state.init_root("operator", password.into()).await.unwrap();
    state
        .database
        .execute_unprepared("INSERT INTO sessions VALUES ('old',1,9999999999999)")
        .await
        .unwrap();
    state.database.close().await.unwrap();

    let state = start(&root).await;
    assert!(state.has_root().await.unwrap());
    assert_eq!(
        state.init_root("other", password.into()).await,
        Err(Error::Conflict)
    );
    async fn inspect(state: &AppState, sessions: i64) -> String {
        let row = state.database.query_one_raw(Statement::from_string(DbBackend::Sqlite,
            "SELECT name,password_hash,(SELECT count(*) FROM sessions) AS active FROM accounts WHERE role='root'"
        )).await.unwrap().unwrap();
        assert_eq!(row.try_get::<String>("", "name").unwrap(), "operator");
        assert_eq!(row.try_get::<i64>("", "active").unwrap(), sessions);
        row.try_get("", "password_hash").unwrap()
    }
    let hash = inspect(&state, 1).await;
    assert!(hash.starts_with("$argon2id$") && !hash.contains(password));
    state.recover_root(password.into()).await.unwrap();
    assert_ne!(hash, inspect(&state, 0).await);
}

#[tokio::test]
async fn migrate_identity_installation_and_require_an_audit_write_for_root() {
    use sea_orm::Database;
    let root = tempdir().unwrap();
    let db_path = root.path().join("db");
    std::fs::create_dir(&db_path).unwrap();
    let url = format!("sqlite://{}/mylink.db?mode=rwc", db_path.display());
    let db = Database::connect(url).await.unwrap();
    Migrator::up(&db, Some(1)).await.unwrap();
    db.execute_unprepared(
        "INSERT INTO accounts(name,role,password_hash,temporary)
        VALUES('existing','sender','synthetic',1)",
    )
    .await
    .unwrap();
    db.close().await.unwrap();

    let state = start(&root).await;
    state
        .database
        .execute_unprepared(
            "CREATE TRIGGER ignore_audit BEFORE INSERT ON audit_events
        BEGIN SELECT RAISE(IGNORE); END",
        )
        .await
        .unwrap();
    assert!(state
        .init_root("first", "synthetic root password".into())
        .await
        .is_err());
    assert!(!state.has_root().await.unwrap());
    state
        .database
        .execute_unprepared("DROP TRIGGER ignore_audit")
        .await
        .unwrap();
    assert_eq!(
        state
            .init_root("existing", "synthetic root password".into())
            .await,
        Err(backend::identity::Error::Conflict)
    );
    state
        .init_root("first", "synthetic root password".into())
        .await
        .unwrap();
}

#[tokio::test]
async fn storage_migration_keeps_existing_accounts_and_audit() {
    let root = tempdir().unwrap();
    std::fs::create_dir(root.path().join("db")).unwrap();
    let url = format!("sqlite://{}/db/mylink.db?mode=rwc", root.path().display());
    let db = sea_orm::Database::connect(&url).await.unwrap();
    Migrator::up(&db, Some(2)).await.unwrap();
    db.execute_unprepared(
        "INSERT INTO accounts(name,role,password_hash,temporary) VALUES('operator','root','stub',0);
         INSERT INTO audit_events(time_ms,actor_role,action,target,result)
         VALUES(unixepoch()*1000,'operator','root.initialize','account/1','success');",
    ).await.unwrap();
    db.close().await.unwrap();
    let state = start(&root).await;
    assert!(state.has_root().await.unwrap());
    let row=state.database.query_one_raw(sea_orm::Statement::from_string(
        sea_orm::DbBackend::Sqlite,
        "SELECT target,previous_value,new_value FROM audit_events WHERE action='root.initialize'",
    )).await.unwrap().unwrap();
    assert_eq!(row.try_get::<String>("", "target").unwrap(), "account/1");
    assert_eq!(
        row.try_get::<Option<i64>>("", "previous_value").unwrap(),
        None
    );
    assert_eq!(row.try_get::<Option<i64>>("", "new_value").unwrap(), None);
}
