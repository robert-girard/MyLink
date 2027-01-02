use axum::{
    body::{to_bytes, Body},
    extract::ConnectInfo,
    http::Request,
    Router,
};
use backend::AppState;
use serde_json::{json, Value};
use std::{
    net::SocketAddr,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::{Duration, SystemTime},
};
use tower::ServiceExt;

const SECRET: &str = "test operator password";
const CLIENT: &str = "192.0.2.5";
struct Site {
    app: Router,
    state: AppState,
    time: Arc<AtomicU64>,
    _root: tempfile::TempDir,
}
impl Site {
    async fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let time = Arc::new(AtomicU64::new(10000));
        let clock = time.clone();
        let mut state = AppState::initialize(
            &format!("sqlite://{}/test.db?mode=rwc", root.path().display()),
            root.path().join("files"),
            move || SystemTime::UNIX_EPOCH + Duration::from_millis(clock.load(Ordering::SeqCst)),
        )
        .await
        .unwrap();
        state.proxy = Some("10.0.0.2".parse().unwrap());
        state.init_root("operator", SECRET.into()).await.unwrap();
        Self {
            app: state.clone().router(root.path().join("public")),
            state,
            time,
            _root: root,
        }
    }

    fn advance(&self, ms: u64) {
        self.time.fetch_add(ms, Ordering::SeqCst);
    }

    async fn send(
        &self,
        method: &str,
        path: &str,
        cookie: &str,
        body: Value,
        ip: &str,
        status: u16,
    ) -> (Value, String) {
        let req = Request::builder()
            .method(method)
            .uri(format!("/api/{path}"))
            .extension(ConnectInfo("10.0.0.2:5000".parse::<SocketAddr>().unwrap()))
            .header("Content-Type", "application/json")
            .header("X-MyLink", "1")
            .header("Cookie", cookie)
            .header("X-Forwarded-For", ip)
            .header("X-Forwarded-Proto", "https")
            .body(Body::from(body.to_string()))
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), status, "{method} {path}");
        assert_eq!(res.headers()["cache-control"], "no-store");
        let cookie = res
            .headers()
            .get("set-cookie")
            .map(|v| {
                let value = v.to_str().unwrap();
                assert!(
                    value.starts_with("__Host-mylink=")
                        && value.contains("HttpOnly; SameSite=Strict")
                        && value.contains("; Secure")
                );
                value.split(';').next().unwrap().to_owned()
            })
            .unwrap_or_default();
        let bytes = to_bytes(res.into_body(), 8192).await.unwrap();
        (
            if bytes.is_empty() {
                Value::Null
            } else {
                serde_json::from_slice(&bytes).unwrap()
            },
            cookie,
        )
    }
    async fn login(&self, name: &str, password: &str) -> String {
        self.send(
            "POST",
            "login",
            "",
            json!({"name":name,"password":password}),
            CLIENT,
            200,
        )
        .await
        .1
    }
    async fn blocked(&self, name: &str, password: &str, ip: &str) -> u64 {
        let (data, cookie) = self
            .send(
                "POST",
                "login",
                "",
                json!({"name":name,"password":password}),
                ip,
                429,
            )
            .await;
        assert!(cookie.is_empty());
        data["deadline"].as_u64().unwrap() - data["now"].as_u64().unwrap()
    }
    async fn api(&self, method: &str, path: &str, cookie: &str, body: Value, status: u16) -> Value {
        self.send(method, path, cookie, body, CLIENT, status)
            .await
            .0
    }
}
#[tokio::test]
async fn proxy_must_supply_one_client_and_https_and_mutations_need_header() {
    let site = Site::new().await;
    for (peer, scheme, ip, header) in [
        ("10.0.0.3:123", "https", CLIENT, "1"),
        ("10.0.0.2:123", "http", CLIENT, "1"),
        ("10.0.0.2:123", "https", "192.0.2.1,192.0.2.2", "1"),
        ("10.0.0.2:123", "https", CLIENT, ""),
    ] {
        let req = Request::post("/api/logout")
            .extension(ConnectInfo(peer.parse::<SocketAddr>().unwrap()))
            .header("X-MyLink", header)
            .header("X-Forwarded-For", ip)
            .header("X-Forwarded-Proto", scheme)
            .body(Body::empty())
            .unwrap();
        assert_eq!(site.app.clone().oneshot(req).await.unwrap().status(), 403);
    }
}
#[tokio::test]
async fn concurrent_failures_count_once_and_delays_are_independent() {
    let site = Site::new().await;
    let fail = || site.blocked("operator", "wrong", CLIENT);
    assert_eq!(tokio::join!(fail(), fail()), (1000, 1000));
    site.advance(1000);
    assert_eq!(fail().await, 2000);
    site.advance(2000);
    assert_eq!(fail().await, 4000);
    site.advance(2000);
    assert_eq!(site.blocked("operator", SECRET, CLIENT).await, 2000);
    assert_eq!(site.blocked("operator", "wrong", "192.0.2.6").await, 1000);
    assert_eq!(site.blocked("unknown", "wrong", CLIENT).await, 1000);
    let data = site
        .api("POST", "delay", "", json!({"name":"operator"}), 200)
        .await;
    assert_eq!(data, json!({"deadline":17000,"now":15000}));
    site.advance(2000);
    for seconds in [8, 16, 32, 64, 128, 256, 512, 1024, 2048, 3600, 3600] {
        assert_eq!(fail().await, seconds * 1000);
        site.advance(seconds * 1000);
    }
    site.login("operator", SECRET).await;
    assert_eq!(fail().await, 1000);
    assert_eq!(site.blocked("operator", "wrong", "192.0.2.6").await, 2000);
}
#[tokio::test]
async fn session_expires_and_logout_and_recovery_revoke() {
    let s = Site::new().await;
    let first = s.login("operator", SECRET).await;
    let second = s.login("operator", SECRET).await;
    assert_ne!(first, second);
    s.api("POST", "logout", &first, Value::Null, 204).await;
    s.api("GET", "session", &first, Value::Null, 401).await;
    let data = s.api("GET", "session", &second, Value::Null, 200).await;
    assert_eq!(
        data,
        json!({"id":1,"name":"operator","role":"root","temporary":false})
    );
    s.advance(86_400_000);
    s.api("GET", "session", &second, Value::Null, 401).await;
    let third = s.login("operator", SECRET).await;
    s.state
        .recover_root("new operator password".into())
        .await
        .unwrap();
    s.api("GET", "session", &third, Value::Null, 401).await;
    s.login("operator", "new operator password").await;
}

const TEMP: &str = "synthetic temporary password";
const NEW: &str = "synthetic permanent password";

impl Site {
    async fn create(&self, actor: &str, name: &str) -> String {
        let result = self
            .api(
                "POST",
                "accounts",
                actor,
                json!({"name":name,"password":TEMP}),
                201,
            )
            .await;
        assert!(result["generated"].is_null());
        let cookie = self.login(name, TEMP).await;
        let (account, fresh) = self
            .send(
                "POST",
                "password",
                &cookie,
                json!({"password":NEW}),
                CLIENT,
                200,
            )
            .await;
        assert_eq!(account["temporary"], false);
        assert_ne!(cookie, fresh);
        fresh
    }
}

#[tokio::test]
async fn temporary_sessions_only_allow_change_and_logout() {
    let s = Site::new().await;
    let root = s.login("operator", SECRET).await;
    s.api("POST", "accounts", "", json!({"name":"alex"}), 401)
        .await;
    let result = s
        .api("POST", "accounts", &root, json!({"name":"alex"}), 201)
        .await;
    let generated = result["generated"].as_str().unwrap();
    assert_eq!(generated.len(), 64);
    s.api("POST", "accounts", &root, json!({"name":"alex"}), 409)
        .await;
    s.api(
        "POST",
        "accounts/2/role",
        &root,
        json!({"role":"admin"}),
        204,
    )
    .await;
    let first = s.login("alex", generated).await;
    let second = s.login("alex", generated).await;
    assert_eq!(
        s.api("GET", "session", &first, json!(null), 200).await["temporary"],
        true
    );
    for (method, path) in [
        ("GET", "accounts"),
        ("POST", "accounts"),
        ("DELETE", "accounts/1"),
    ] {
        s.api(method, path, &first, json!({"name":"another"}), 403)
            .await;
    }
    for value in [generated, "short"] {
        s.api("POST", "password", &first, json!({"password":value}), 422)
            .await;
    }
    let replace = |cookie| {
        s.send(
            "POST",
            "password",
            cookie,
            json!({"password":NEW}),
            CLIENT,
            200,
        )
    };
    let upload = json!({"file_name":"sample.txt","bytes":3});
    s.api("POST", "uploads", &first, upload.clone(), 403).await;
    let (_, active) = replace(&first).await;
    s.api("POST", "uploads", &active, upload, 201).await;
    for old in [first, second] {
        s.api("GET", "session", &old, json!(null), 401).await;
    }
    s.api("POST", "password", &active, json!({"password":TEMP}), 403)
        .await;
    let list = s.api("GET", "accounts", &active, json!(null), 200).await;
    assert_eq!(
        list[0],
        json!({"id":2,"name":"alex","role":"admin","temporary":false})
    );
    s.login("alex", NEW).await;
}

#[tokio::test]
async fn t15_only_root_manages_an_administrator_and_nobody_manages_root() {
    let s = Site::new().await;
    let root = s.login("operator", SECRET).await;
    let alice = s.create(&root, "alice").await;
    for (method, path, body) in [
        ("GET", "accounts", json!(null)),
        ("POST", "accounts", json!({"name":"bob"})),
        ("POST", "accounts/2/role", json!({"role":"admin"})),
        ("POST", "accounts/2/reset", json!({})),
        ("DELETE", "accounts/2", json!(null)),
    ] {
        s.api(method, path, &alice, body, 403).await;
    }
    s.api(
        "POST",
        "accounts/2/role",
        &root,
        json!({"role":"admin"}),
        204,
    )
    .await;
    let bob = s.create(&alice, "bob").await;
    s.api(
        "POST",
        "accounts/3/role",
        &alice,
        json!({"role":"admin"}),
        204,
    )
    .await;
    for (actor, id) in [(&alice, 3), (&alice, 1), (&root, 1)] {
        let path = format!("accounts/{id}");
        s.api("POST", &format!("{path}/reset"), actor, json!({}), 403)
            .await;
        s.api(
            "POST",
            &format!("{path}/role"),
            actor,
            json!({"role":"sender"}),
            403,
        )
        .await;
        s.api("DELETE", &path, actor, json!(null), 403).await;
    }
    let other = s.login("bob", NEW).await;
    let reset = s
        .api("POST", "accounts/3/reset", &root, json!({}), 200)
        .await;
    for old in [bob, other] {
        s.api("GET", "session", &old, json!(null), 401).await;
    }
    let fresh = s.login("bob", reset["generated"].as_str().unwrap()).await;
    s.api("DELETE", "accounts/3", &root, json!(null), 204).await;
    s.api("GET", "session", &fresh, json!(null), 401).await;
    let sender = s.create(&alice, "sender").await;
    s.api(
        "POST",
        "accounts/4/reset",
        &alice,
        json!({"password":TEMP}),
        200,
    )
    .await;
    s.api("GET", "session", &sender, json!(null), 401).await;
    let fresh = s.login("sender", TEMP).await;
    s.api("DELETE", "accounts/4", &alice, json!(null), 204)
        .await;
    s.api("GET", "session", &fresh, json!(null), 401).await;
    s.api(
        "POST",
        "accounts/2/role",
        &root,
        json!({"role":"sender"}),
        204,
    )
    .await;
    s.api("GET", "accounts", &alice, json!(null), 403).await;
}

#[path = "identity/audit.rs"]
mod audit;
