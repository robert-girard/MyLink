use super::*;
use sea_orm::{ConnectionTrait, DbBackend, Statement};

async fn events(state: &AppState) -> Vec<String> {
    state
        .database
        .query_all_raw(Statement::from_string(
            DbBackend::Sqlite,
            "SELECT time_ms || ':' || actor_role || ':' || coalesce(actor_id,'-') || ':' ||
     action || ':' || target || ':' || result AS event FROM audit_events ORDER BY id",
        ))
        .await
        .unwrap()
        .iter()
        .map(|row| row.try_get("", "event").unwrap())
        .collect()
}

#[tokio::test]
async fn actions_use_actor_snapshots_and_safe_targets_and_survive_removal_and_restart() {
    let s = Site::new().await;
    let root = s.login("operator", SECRET).await;
    let alice = s.create(&root, "private login").await;
    s.advance(5);
    s.api(
        "POST",
        "accounts/2/role",
        &root,
        json!({"role":"admin"}),
        204,
    )
    .await;
    s.api(
        "POST",
        "accounts/1/reset",
        &alice,
        json!({"password":TEMP}),
        403,
    )
    .await;
    s.api(
        "POST",
        "accounts/2/role",
        &root,
        json!({"role":"sender"}),
        204,
    )
    .await;
    s.api("POST", "accounts", &alice, json!({"name":"hidden"}), 403)
        .await;
    s.api("POST", "accounts/2/reset", &root, json!({}), 200)
        .await;
    s.api("DELETE", "accounts/2", &root, Value::Null, 204).await;
    s.api("GET", "accounts", "", Value::Null, 401).await;
    s.state.recover_root(NEW.into()).await.unwrap();
    let expected = [
        "10000:operator:-:root.initialize:account/1:success",
        "10000:root:1:account.create:account/2:success",
        "10005:root:1:account.promote:account/2:success",
        "10005:admin:2:account.reset:account/1:denied",
        "10005:root:1:account.demote:account/2:success",
        "10005:sender:2:account.create:accounts:denied",
        "10005:root:1:account.reset:account/2:success",
        "10005:root:1:account.remove:account/2:success",
        "10005:anonymous:-:account.list:accounts:denied",
        "10005:operator:-:root.recover:account/1:success",
    ];
    assert_eq!(events(&s.state).await, expected);
    s.state.database.close().await.unwrap();
    let state = AppState::initialize(
        &format!("sqlite://{}/test.db?mode=rw", s._root.path().display()),
        s._root.path().join("files"),
        || SystemTime::UNIX_EPOCH + Duration::from_millis(10006),
    )
    .await
    .unwrap();
    assert_eq!(events(&state).await, expected);
}

#[tokio::test]
async fn failed_audit_write_rolls_back_mutations_and_session_revocation() {
    let s = Site::new().await;
    let root = s.login("operator", SECRET).await;
    let alice = s.create(&root, "alice").await;
    let before = events(&s.state).await;
    s.state
        .database
        .execute_unprepared(
            "CREATE TRIGGER fail_audit BEFORE INSERT ON audit_events
          BEGIN SELECT RAISE(ABORT,'synthetic sensitive database text'); END",
        )
        .await
        .unwrap();
    for (method, path, body) in [
        ("POST", "accounts", json!({"name":"bob"})),
        ("POST", "accounts/2/role", json!({"role":"admin"})),
        ("DELETE", "accounts/2", Value::Null),
        ("POST", "accounts/2/reset", json!({"password":TEMP})),
    ] {
        s.api(method, path, &root, body, 500).await;
    }
    assert!(s.state.recover_root(NEW.into()).await.is_err());
    let accounts = s.api("GET", "accounts", &root, Value::Null, 200).await;
    assert_eq!(accounts.as_array().unwrap().len(), 2);
    assert_eq!(
        s.api("GET", "session", &alice, Value::Null, 200).await["role"],
        "sender"
    );
    s.login("operator", SECRET).await;
    s.login("alice", NEW).await;
    assert_eq!(events(&s.state).await, before);
}
