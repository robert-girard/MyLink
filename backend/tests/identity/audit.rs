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

const DAY: u64 = 86_400_000;
const RETENTION: &str = "audit/retention";

#[tokio::test]
async fn root_only_read_filter_and_policy_change_with_recorded_denials() {
    let s = Site::new().await;
    let root = s.login("operator", SECRET).await;
    let other = s.create(&root, "private display name").await;
    s.api("GET", "audit", &other, Value::Null, 403).await;
    s.api(
        "POST",
        "accounts/2/role",
        &root,
        json!({"role":"admin"}),
        204,
    )
    .await;
    s.advance(1);
    for (method, path) in [
        ("GET", "audit?q=operator"),
        ("GET", RETENTION),
        ("PUT", RETENTION),
    ] {
        s.api(method, path, &other, json!({"days":3}), 403).await;
    }
    s.api("GET", "audit", "", Value::Null, 401).await;
    assert_eq!(
        s.api("GET", RETENTION, &root, Value::Null, 200).await["days"],
        90
    );
    for invalid in [0, -1, i64::MAX] {
        s.api("PUT", RETENTION, &root, json!({"days":invalid}), 422)
            .await;
    }
    let filter="audit?actor_id=2&actor_role=admin&result=denied&action=audit.policy.update&target=retention&from_ms=10001&until_ms=10002&q=UPDATE";
    let result = s.api("GET", filter, &root, Value::Null, 200).await;
    assert_eq!(result.as_array().unwrap().len(), 1);
    assert_eq!(result[0]["actor_role"], "admin");
    assert_eq!(result[0]["time_ms"], 10001);
    assert!(result[0]["new_days"].is_null());
    for suffix in [
        "?from_ms=10002",
        "?until_ms=10000",
        "?q=private",
        "?actor_id=3",
        "?result=denied&actor_role=root",
    ] {
        assert_eq!(
            s.api("GET", &format!("audit{suffix}"), &root, Value::Null, 200)
                .await,
            json!([])
        );
    }
    s.api("PUT", RETENTION, &root, json!({"days":7}), 200).await;
    let all = s.api("GET", "audit", &root, Value::Null, 200).await;
    assert_eq!(all[0]["previous_days"], 90);
    assert_eq!(all[0]["new_days"], 7);
    assert_eq!(all[0]["result"], "success");
    let cursor = all[0]["id"].as_i64().unwrap();
    let older = s
        .api(
            "GET",
            &format!("audit?before_id={cursor}"),
            &root,
            Value::Null,
            200,
        )
        .await;
    assert_eq!(&all.as_array().unwrap()[1..], older.as_array().unwrap());
    assert!(!all.to_string().contains("private"));
    s.api("DELETE", "audit", &root, Value::Null, 405).await;
}

#[tokio::test]
async fn expired_records_stay_hidden_between_sweeps_and_after_increasing_retention() {
    let s = Site::new().await;
    s.advance(90 * DAY - 1);
    let root = s.login("operator", SECRET).await;
    assert_eq!(
        s.api("GET", "audit", &root, Value::Null, 200).await[0]["action"],
        "root.initialize"
    );
    s.advance(1);
    assert_eq!(
        s.api("GET", "audit", &root, Value::Null, 200).await,
        json!([])
    );
    s.api("PUT", RETENTION, &root, json!({"days":120}), 200)
        .await;
    assert_eq!(events(&s.state).await.len(), 1);
    s.advance(3 * DAY);
    let root = s.login("operator", SECRET).await;
    s.state
        .database
        .execute_unprepared(
            "CREATE TRIGGER prevent_setting BEFORE INSERT ON audit_events
       BEGIN SELECT RAISE(ABORT,'trigger'); END",
        )
        .await
        .unwrap();
    s.api("PUT", RETENTION, &root, json!({"days":2}), 500).await;
    assert_eq!(
        s.api("GET", RETENTION, &root, Value::Null, 200).await["days"],
        120
    );
    assert_eq!(events(&s.state).await.len(), 1);
    s.state
        .database
        .execute_unprepared("DROP TRIGGER prevent_setting")
        .await
        .unwrap();
    s.api("PUT", RETENTION, &root, json!({"days":2}), 200).await;
    assert_eq!(events(&s.state).await.len(), 1);
    s.advance(2 * DAY - 1);
    s.state.purge_audit().await.unwrap();
    assert_eq!(events(&s.state).await.len(), 1);
    s.advance(1);
    s.state.purge_audit().await.unwrap();
    assert!(events(&s.state).await.is_empty());
}

#[tokio::test]
async fn restart_purges_events_that_expired_during_downtime() {
    let s = Site::new().await;
    let root = s.login("operator", SECRET).await;
    s.advance(1);
    s.api("PUT", RETENTION, &root, json!({"days":3}), 200).await;
    s.state.database.close().await.unwrap();
    let state = AppState::initialize(
        &format!("sqlite://{}/test.db?mode=rw", s._root.path().display()),
        s._root.path().join("files"),
        || SystemTime::UNIX_EPOCH + Duration::from_millis(10000 + 3 * DAY),
    )
    .await
    .unwrap();
    assert_eq!(
        events(&state).await,
        ["10001:root:1:audit.policy.update:retention:success"]
    );
}
