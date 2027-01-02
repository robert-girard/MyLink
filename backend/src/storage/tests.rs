use crate::AppState;
use axum::{
    body::{to_bytes, Body, Bytes},
    extract::ConnectInfo,
    http::Request,
};
use futures_util::{stream, StreamExt};
use sea_orm::{ConnectionTrait, QueryResult};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    net::SocketAddr,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::{Duration, SystemTime},
};
use tower::ServiceExt;

pub(super) struct Site {
    pub(super) state: AppState,
    clock: Arc<AtomicU64>,
    root: tempfile::TempDir,
}

impl Site {
    async fn open(root: &tempfile::TempDir, clock: Arc<AtomicU64>) -> AppState {
        let state = AppState::initialize(
            &format!("sqlite://{}/db?mode=rwc", root.path().display()),
            root.path().join("files"),
            move || SystemTime::UNIX_EPOCH + Duration::from_millis(clock.load(Ordering::SeqCst)),
        )
        .await
        .unwrap();
        state.recover_storage().await.unwrap();
        state
    }
    pub(super) async fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let clock = Arc::new(AtomicU64::new(1000));
        let state = Self::open(&root, clock.clone()).await;
        for id in 1..=6 {
            let role = match id {
                1 => "root",
                2 => "admin",
                _ => "sender",
            };
            let digest = hex::encode(Sha256::digest(id.to_string()));
            state.database.execute_raw(sql!("INSERT INTO accounts(id,name,role,password_hash,temporary) VALUES(?,?,?,'stub',?)",id,id.to_string(),role,id==6)).await.unwrap();
            state
                .database
                .execute_raw(sql!(
                    "INSERT INTO sessions VALUES(?,?,9999999999)",
                    digest,
                    id
                ))
                .await
                .unwrap();
        }
        Self { root, state, clock }
    }
    async fn restart(&mut self) {
        self.state = Self::open(&self.root, self.clock.clone()).await;
    }
    fn advance(&self, ms: u64) {
        self.clock.fetch_add(ms, Ordering::SeqCst);
    }
    pub(super) async fn row(&self, query: &str) -> QueryResult {
        self.state
            .database
            .query_one_raw(sea_orm::Statement::from_string(
                sea_orm::DbBackend::Sqlite,
                query,
            ))
            .await
            .unwrap()
            .unwrap()
    }
    async fn number(&self, query: &str) -> i64 {
        self.row(query).await.try_get_by_index(0).unwrap()
    }
    async fn call(&self, user: i32, method: &str, path: &str, body: Body) -> (u16, Value) {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .extension(ConnectInfo("127.0.0.1:5000".parse::<SocketAddr>().unwrap()))
            .header("Cookie", format!("mylink-dev={user}"))
            .header("X-MyLink", "1")
            .header("Content-Type", "application/json")
            .body(body)
            .unwrap();
        let response = self
            .state
            .clone()
            .router(self.root.path().join("public"))
            .oneshot(request)
            .await
            .unwrap();
        let status = response.status().as_u16();
        let data = to_bytes(response.into_body(), 8192).await.unwrap();
        (status, serde_json::from_slice(&data).unwrap_or_default())
    }
    async fn api(&self, user: i32, method: &str, path: &str, input: Value, expected: u16) -> Value {
        let (status, data) = self
            .call(user, method, path, Body::from(input.to_string()))
            .await;
        assert_eq!(status, expected, "{method} {path} returned {data}");
        data
    }
    async fn reserve(&self, user: i32, bytes: i64) -> String {
        let response = self
            .api(
                user,
                "POST",
                "/api/uploads",
                json!({"file_name":"report.pdf","bytes":bytes}),
                201,
            )
            .await;
        format!("/api/uploads/{}", response["upload_id"].as_str().unwrap())
    }
    pub(super) async fn publish(&self, user: i32) -> Value {
        let path = self.reserve(user, 3).await;
        let (status, data) = self.call(user, "PUT", &path, Body::from("abc")).await;
        assert_eq!(status, 200);
        data
    }
    async fn cancel(&self, user: i32, item: &Value) {
        self.api(
            user,
            "DELETE",
            &format!("/api/shares/{}", item["share_id"].as_str().unwrap()),
            Value::Null,
            204,
        )
        .await;
    }
    fn files(&self) -> usize {
        fs::read_dir(&self.state.files).unwrap().count()
    }
}

const SETTINGS: &str = "/api/storage/settings";
const UPLOADS: &str = "/api/uploads";

#[tokio::test]
async fn slot_ten_and_abort_are_serialized() {
    let s = Site::new().await;
    for user in 1..=3 {
        for _ in 0..3 {
            s.publish(user).await;
        }
        let result = s
            .api(
                user,
                "POST",
                UPLOADS,
                json!({"file_name":"x","bytes":1}),
                422,
            )
            .await;
        assert_eq!(result["limit"], "sender_slots");
    }
    let barrier = tokio::sync::Barrier::new(2);
    let race = async |user| {
        barrier.wait().await;
        s.call(
            user,
            "POST",
            UPLOADS,
            Body::from(r#"{"file_name":"x","bytes":1}"#),
        )
        .await
    };
    let (a, b) = tokio::join!(race(4), race(5));
    let (winner, loser, owner) = if a.0 == 201 { (a, b, 4) } else { (b, a, 5) };
    assert_eq!((winner.0, loser.0), (201, 422));
    assert_eq!(loser.1["limit"], "global_slots");
    let path = format!("/api/uploads/{}", winner.1["upload_id"].as_str().unwrap());
    s.api(owner, "DELETE", &path, Value::Null, 204).await;
    s.reserve(9 - owner, 1).await;
    assert_eq!(s.number("SELECT count(*) FROM reservations").await, 1);
    assert_eq!(s.files(), 9);
}

#[tokio::test]
async fn exact_decimal_bytes_and_setting_audit() {
    let s = Site::new().await;
    let mut settings = s.api(2, "GET", SETTINGS, Value::Null, 200).await;
    assert_eq!(
        settings,
        json!({"global_slots":10,"sender_slots":3,"file_bytes":3000000000i64,"total_bytes":10000000000i64,
        "retries":3,"interruption_seconds":600,"lifetime_seconds":86400,"cooldown_seconds":900})
    );
    for bytes in [3_000_000_000, 3_000_000_000, 2_000_000_000] {
        s.reserve(1, bytes).await;
    }
    let result = s
        .api(
            3,
            "POST",
            UPLOADS,
            json!({"bytes":3_000_000_000i64,"file_name":"x"}),
            422,
        )
        .await;
    assert_eq!(result["limit"], "total_bytes");
    s.reserve(3, 2_000_000_000).await;
    assert_eq!(
        s.number("SELECT sum(bytes) FROM objects").await,
        10_000_000_000
    );
    s.advance(600_000);
    settings["file_bytes"] = json!(2_500_000_001i64);
    s.api(1, "PUT", SETTINGS, settings.clone(), 422).await;
    settings["file_bytes"] = json!(2_500_000_000i64);
    s.api(3, "PUT", SETTINGS, settings.clone(), 403).await;
    s.api(2, "PUT", SETTINGS, settings, 200).await;
    assert_eq!(
        s.number("SELECT previous_value FROM audit_events WHERE target='file_bytes'")
            .await,
        3_000_000_000
    );
    assert_eq!(
        s.number("SELECT new_value FROM audit_events WHERE target='file_bytes'")
            .await,
        2_500_000_000
    );
    s.reserve(1, 2_500_000_000).await;
    let result = s
        .api(
            1,
            "POST",
            UPLOADS,
            json!({"bytes":2_500_000_001i64,"file_name":"x"}),
            422,
        )
        .await;
    assert_eq!(result["limit"], "file_bytes");
}

#[tokio::test]
async fn private_metadata_lifetime_and_history() {
    let mut s = Site::new().await;
    let mut settings = s.api(2, "GET", SETTINGS, Value::Null, 200).await;
    settings["lifetime_seconds"] = json!(120);
    settings["retries"] = json!(4);
    settings["interruption_seconds"] = json!(240);
    s.api(2, "PUT", SETTINGS, settings, 200).await;
    let mut input = json!({"bytes":3,"file_name":"../../private.pdf"});
    s.api(0, "POST", UPLOADS, input.clone(), 401).await;
    s.api(6, "POST", UPLOADS, input.clone(), 403).await;
    for n in [0, -1, 121] {
        input["lifetime_seconds"] = json!(n);
        s.api(3, "POST", UPLOADS, input.clone(), 422).await;
    }
    input["lifetime_seconds"] = json!(60);
    input["reference"] = json!("🦀".repeat(101));
    s.api(3, "POST", UPLOADS, input.clone(), 422).await;
    input["reference"] = json!("🦀".repeat(100));
    input["password"] = json!("Private password");
    let reservation = s.api(3, "POST", UPLOADS, input, 201).await;
    let path = format!(
        "/api/uploads/{}",
        reservation["upload_id"].as_str().unwrap()
    );
    s.api(1, "PUT", &path, Value::Null, 404).await;
    s.advance(5000);
    let (status, data) = s.call(3, "PUT", &path, Body::from("abc")).await;
    assert_eq!(status, 200);
    assert_eq!(data["available_ms"], 6000);
    assert_eq!(data["expires_ms"], 66000);
    assert_eq!(data["reference"], "🦀".repeat(100));
    let id = data["share_id"].as_str().unwrap();
    let route = data["route"].as_str().unwrap().strip_prefix('/').unwrap();
    assert_eq!(route.split('-').count(), 5);
    assert!(route
        .split('-')
        .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase())));
    let row = s.row("SELECT * FROM shares").await;
    let object: String = row.try_get("", "object_id").unwrap();
    let hash: String = row.try_get("", "password_hash").unwrap();
    assert!(hash.starts_with("$argon2id$"));
    assert!(!hash.contains("Private"));
    assert_eq!(row.try_get::<i64>("", "retries").unwrap(), 4);
    assert_eq!(row.try_get::<i64>("", "interruption_seconds").unwrap(), 240);
    assert_ne!(object, id);
    assert_eq!(fs::read(s.state.files.join(&object)).unwrap(), b"abc");
    s.restart().await;
    for path in [
        format!("/{id}"),
        format!("/files/{object}"),
        format!("/data/files/{object}"),
    ] {
        s.api(0, "GET", &path, Value::Null, 404).await;
    }
    let cancel = format!("/api/shares/{id}");
    s.api(0, "GET", &cancel, Value::Null, 401).await;
    s.api(1, "GET", &cancel, Value::Null, 404).await;
    let active = s.api(3, "GET", &cancel, Value::Null, 200).await;
    assert_eq!(active["share_id"], id);
    assert_eq!(active["file_name"], "../../private.pdf");
    assert_eq!(active["route"], data["route"]);
    s.api(1, "DELETE", &cancel, Value::Null, 404).await;
    s.api(0, "DELETE", &cancel, Value::Null, 401).await;
    assert_eq!(s.number("SELECT count(*) FROM shares").await, 1);
    s.advance(60_000);
    s.api(3, "GET", &cancel, Value::Null, 404).await;
    assert_eq!(s.files(), 0);
    assert_eq!(s.number("SELECT count(*) FROM shares").await, 0);
    assert_eq!(
        s.number(
            "SELECT removed_ms FROM share_records WHERE cause='expired' AND reference IS NOT NULL"
        )
        .await,
        66000
    );
    s.advance(604_800_000);
    s.restart().await;
    assert_eq!(s.number("SELECT count(*) FROM share_records").await, 0);
    assert!(s.number("SELECT count(*) FROM audit_events").await > 0);
}

fn force_routes(s: &mut Site, names: &'static [&'static str]) {
    let candidates = std::sync::Mutex::new(names.iter().copied());
    s.state.candidate = Arc::new(move || {
        candidates
            .lock()
            .unwrap()
            .next()
            .expect("unexpected extra candidate")
            .to_string()
    });
}

#[tokio::test]
async fn simultaneous_publications_and_cooldown_boundaries() {
    const A: &str = "river-lamp-moon";
    const B: &str = "lamp-cloud-moon";
    const C: &str = "lamp-cloud-tree";
    for seconds in [900, 300] {
        let mut s = Site::new().await;
        let mut settings = s.api(1, "GET", SETTINGS, Value::Null, 200).await;
        settings["cooldown_seconds"] = json!(seconds);
        s.api(2, "PUT", SETTINGS, settings, 200).await;
        force_routes(&mut s, &[A, A, B]);
        let (a, b) = tokio::join!(s.reserve(3, 3), s.reserve(4, 4));
        let barrier = tokio::sync::Barrier::new(2);
        let finish = async |user, path: &str| {
            barrier.wait().await;
            s.call(
                user,
                "PUT",
                path,
                Body::from(if user == 3 { "abc" } else { "abcd" }),
            )
            .await
        };
        let ((sa, first), (sb, second)) = tokio::join!(finish(3, &a), finish(4, &b));
        assert_eq!((sa, sb), (200, 200));
        assert_ne!(first["route"], second["route"]);
        for (published, size) in [(&first, 3), (&second, 4)] {
            let path = format!("/api/receive{}", published["route"].as_str().unwrap());
            let public = s.api(0, "GET", &path, Value::Null, 200).await;
            assert_eq!(public["file"]["size"], size);
            assert!(public.get("share_id").is_none() && public.get("reference").is_none());
        }
        let (owner, old) = if first["route"] == format!("/{A}") {
            (3, first)
        } else {
            (4, second)
        };
        s.cancel(owner, &old).await;
        assert_eq!(
            s.number("SELECT count(*) FROM pragma_table_info('cooldowns')")
                .await,
            2
        );
        assert_eq!(s.number("SELECT length(digest) FROM cooldowns").await, 32);
        let deadline = s.number("SELECT until_ms FROM cooldowns").await;
        assert_eq!(deadline, 1000 + seconds * 1000);
        s.advance(180_000);
        s.restart().await;
        assert_eq!(s.number("SELECT until_ms FROM cooldowns").await, deadline);
        force_routes(&mut s, &[A, C, A]);
        s.advance((seconds * 1000 - 180_001) as u64);
        assert_eq!(s.publish(5).await["route"], format!("/{C}"));
        s.advance(1);
        let reused = s.publish(5).await;
        assert_eq!(reused["route"], old["route"]);
        assert_ne!(reused["share_id"], old["share_id"]);
        assert_eq!(s.number("SELECT count(*) FROM cooldowns").await, 0);
        assert_eq!(
            s.number("SELECT count(*) FROM share_records WHERE cause='canceled'")
                .await,
            1
        );
        s.api(
            owner,
            "DELETE",
            &format!("/api/shares/{}", old["share_id"].as_str().unwrap()),
            Value::Null,
            404,
        )
        .await;
        assert_eq!(s.files(), 3);
    }
}

#[tokio::test]
async fn failed_unlink_stays_disabled_charged_and_retries_on_restart() {
    let mut s = Site::new().await;
    let item = s.publish(4).await;
    let id = item["share_id"].as_str().unwrap();
    let path = format!("/api/admin/shares/{id}");
    let file = fs::read_dir(&s.state.files)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    // Simulate a filesystem that refuses unlink even for a privileged test process.
    let backup = s.root.path().join("held");
    fs::rename(&file, &backup).unwrap();
    fs::create_dir(&file).unwrap();
    s.api(3, "DELETE", &path, Value::Null, 403).await;
    s.api(2, "DELETE", &path, Value::Null, 204).await;
    s.restart().await;
    assert_eq!(s.number("SELECT count(*) FROM shares").await, 0);
    assert_eq!(s.number("SELECT sum(bytes) FROM objects").await, 3);
    assert_eq!(s.number("SELECT count(*) FROM share_records").await, 1);
    assert_eq!(
        s.number(
            "SELECT count(*) FROM audit_events WHERE action='share.cancel' AND result='denied'"
        )
        .await,
        1
    );
    assert_eq!(
        s.row("SELECT target FROM audit_events WHERE action='share.cancel' AND result='success'")
            .await
            .try_get::<String>("", "target")
            .unwrap(),
        id
    );
    s.api(1, "DELETE", &path, Value::Null, 404).await;
    let mut settings = s.api(2, "GET", SETTINGS, Value::Null, 200).await;
    settings["total_bytes"] = json!(100_000_000);
    s.api(1, "PUT", SETTINGS, settings, 200).await;
    let response = s
        .api(
            5,
            "POST",
            UPLOADS,
            json!({"file_name":"x","bytes":99_999_998}),
            422,
        )
        .await;
    assert_eq!(response["limit"], "total_bytes");
    fs::remove_dir(&file).unwrap();
    fs::rename(backup, &file).unwrap();
    s.restart().await;
    assert_eq!(s.files(), 0);
    assert_eq!(s.number("SELECT count(*) FROM objects").await, 0);
    assert_eq!(s.number("SELECT count(*) FROM share_records").await, 1);
    s.reserve(5, 100_000_000).await;
}

#[tokio::test]
async fn failed_writes_and_downtime_never_publish() {
    let mut s = Site::new().await;
    let broken = Body::from_stream(stream::iter([
        Ok(Bytes::from_static(b"abc")),
        Err(std::io::Error::other("Private")),
    ]));
    for body in [Body::from("ab"), Body::from("abcd"), broken] {
        let reservation = s
            .api(
                3,
                "POST",
                UPLOADS,
                json!({"file_name":"private","reference":"label","bytes":3}),
                201,
            )
            .await;
        let path = format!(
            "/api/uploads/{}",
            reservation["upload_id"].as_str().unwrap()
        );
        assert_eq!(s.call(3, "PUT", &path, body).await.0, 422);
        assert_eq!(s.files(), 0);
        assert_eq!(s.number("SELECT count(*) FROM reservations").await, 0);
        assert_eq!(s.number("SELECT count(*) FROM objects").await, 0);
    }
    assert_eq!(s.number("SELECT count(*) FROM share_records").await, 0);
    s.reserve(4, 5).await;
    let object: String = s
        .row("SELECT object_id FROM reservations")
        .await
        .try_get("", "object_id")
        .unwrap();
    s.state
        .database
        .execute_unprepared("UPDATE reservations SET start_by_ms=NULL")
        .await
        .unwrap();
    fs::write(s.state.files.join(object), b"ab").unwrap();
    let published = s.publish(5).await;
    assert_eq!(published["expires_ms"], 86_401_000);
    s.restart().await;
    assert_eq!(s.files(), 1);
    assert_eq!(s.number("SELECT count(*) FROM reservations").await, 0);
    s.advance(86_400_000);
    s.restart().await;
    assert_eq!(s.files(), 0);
    assert_eq!(
        s.number("SELECT count(*) FROM share_records WHERE cause='expired'")
            .await,
        1
    );
    s.advance(900_000);
    s.restart().await;
    assert_eq!(s.number("SELECT count(*) FROM cooldowns").await, 0);
}

#[tokio::test]
async fn account_removal_and_abort_stop_stalled_writers() {
    for account in [true, false] {
        let s = Site::new().await;
        let published = s.publish(3).await;
        let upload = s.reserve(3, 10).await;
        let (started, ready) = tokio::sync::oneshot::channel();
        let body = Body::from_stream(
            stream::once(async move {
                started.send(()).unwrap();
                Ok::<_, std::io::Error>(Bytes::from_static(b"partial"))
            })
            .chain(stream::pending()),
        );
        let stop = async {
            ready.await.unwrap();
            assert_eq!(s.files(), 2);
            s.api(3, "PUT", &upload, Value::Null, 404).await;
            if account {
                s.api(1, "DELETE", "/api/accounts/3", Value::Null, 204)
                    .await;
            } else {
                s.api(3, "DELETE", &upload, Value::Null, 204).await;
            }
        };
        let result = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(s.call(3, "PUT", &upload, body), stop)
        })
        .await
        .unwrap();
        assert_eq!(result.0 .0, 404);
        if !account {
            s.cancel(3, &published).await;
        } else {
            s.state.database.execute_unprepared("INSERT INTO accounts(name,role,password_hash,temporary) VALUES('3','sender','stub',0)").await.unwrap();
            assert_ne!(s.number("SELECT id FROM accounts WHERE name='3'").await, 3);
        }
        assert_eq!(
            s.number("SELECT sender_id FROM share_records WHERE cause='canceled'")
                .await,
            3
        );
        assert_eq!(s.files(), 0);
        assert_eq!(s.number("SELECT count(*) FROM objects").await, 0);
        assert_eq!(s.number("SELECT count(*) FROM reservations").await, 0);
    }
}

#[tokio::test]
async fn audit_errors_roll_back_settings_and_cancellation() {
    let s = Site::new().await;
    let published = s.publish(4).await;
    s.state.database.execute_unprepared("CREATE TRIGGER fail_audit BEFORE INSERT ON audit_events BEGIN SELECT RAISE(ABORT,'test'); END").await.unwrap();
    let mut settings = s.api(2, "GET", SETTINGS, Value::Null, 200).await;
    settings["sender_slots"] = json!(5);
    s.api(1, "PUT", SETTINGS, settings, 500).await;
    s.api(
        2,
        "DELETE",
        &format!(
            "/api/admin/shares/{}",
            published["share_id"].as_str().unwrap()
        ),
        Value::Null,
        500,
    )
    .await;
    assert_eq!(
        s.number("SELECT sender_slots FROM storage_settings").await,
        3
    );
    assert_eq!(s.number("SELECT count(*) FROM shares").await, 1);
    assert_eq!(s.number("SELECT count(*) FROM cooldowns").await, 0);
    assert_eq!(s.files(), 1);
}

#[tokio::test]
async fn dropping_the_http_handler_cleans_up_the_partial_upload() {
    let s = Site::new().await;
    let path = s.reserve(3, 10).await;
    let (started, ready) = tokio::sync::oneshot::channel();
    let body = Body::from_stream(
        stream::once(async move {
            started.send(()).unwrap();
            Ok::<_, std::io::Error>(Bytes::from_static(b"partial"))
        })
        .chain(stream::pending()),
    );
    {
        let handler = s.call(3, "PUT", &path, body);
        tokio::select! {
            _ = handler => panic!("stalled upload completed"),
            _ = ready => {}
        }
    }
    tokio::time::timeout(Duration::from_secs(5), async {
        while s.number("SELECT count(*) FROM objects").await != 0 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(s.files(), 0);
    assert_eq!(s.number("SELECT count(*) FROM share_records").await, 0);
}

mod receive;
