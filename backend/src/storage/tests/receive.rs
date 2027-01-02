use super::*;

const SECRET: &str = "private password";
const A: &str = "river-lamp-moon";
const B: &str = "lamp-cloud-moon";

async fn protected(s: &Site) -> Value {
    let reservation = s.api(3, "POST", UPLOADS,
        json!({"file_name":"hidden.pdf", "bytes":3, "reference":"sender only", "password":SECRET}), 201).await;
    let path = format!(
        "/api/uploads/{}",
        reservation["upload_id"].as_str().unwrap()
    );
    let (status, item) = s.call(3, "PUT", &path, Body::from("abc")).await;
    assert_eq!(status, 200);
    item
}

async fn receive(
    s: &Site,
    route: &str,
    ip: u8,
    cookie: &str,
    password: Option<&str>,
    status: u16,
) -> (Value, String) {
    let req = Request::builder()
        .method(if password.is_some() { "POST" } else { "GET" })
        .uri(format!("/api/receive/{route}"))
        .extension(ConnectInfo(SocketAddr::from(([127, 0, 0, ip], 5000))))
        .header("Cookie", cookie)
        .header("X-MyLink", "1")
        .header("Content-Type", "application/json")
        .body(Body::from(json!({"password":password}).to_string()))
        .unwrap();
    let res = s
        .state
        .clone()
        .router(s.root.path().join("public"))
        .oneshot(req)
        .await
        .unwrap();
    assert_eq!(res.status(), status);
    assert_eq!(res.headers()["cache-control"], "no-store");
    let cookie = res
        .headers()
        .get("set-cookie")
        .map(|header| {
            assert_eq!(password, Some(SECRET));
            let raw = header.to_str().unwrap();
            assert!(
                raw.starts_with("mylink-unlock-dev=") && raw.contains("HttpOnly; SameSite=Strict")
            );
            raw.split(';').next().unwrap().to_owned()
        })
        .unwrap_or_default();
    let body = to_bytes(res.into_body(), 8192).await.unwrap();
    let data: Value = serde_json::from_slice(&body).unwrap_or_default();
    if data["state"] == "protected" {
        assert_eq!(
            data,
            json!({"state":"protected","deadline":data["deadline"],"now":s.state.millis()})
        );
    }
    (data, cookie)
}

#[tokio::test]
async fn sender_policy_exposes_only_the_two_form_limits() {
    let s = Site::new().await;
    let path = "/api/uploads/limits";
    for (user, status) in [(0, 401), (6, 403)] {
        s.api(user, "GET", path, Value::Null, status).await;
    }
    assert_eq!(
        s.api(3, "GET", path, Value::Null, 200).await,
        json!({"file_bytes":3000000000i64,"lifetime_seconds":86400})
    );
}

#[tokio::test]
async fn failures_are_independent_capped_and_clear_on_success() {
    let mut s = Site::new().await;
    force_routes(&mut s, &[A, B]);
    protected(&s).await;
    protected(&s).await;
    assert_eq!(
        s.number("SELECT count(DISTINCT password_hash) FROM shares")
            .await,
        2
    );
    for ms in [1000, 2000, 4000] {
        let (locked, _) = receive(&s, A, 1, "", Some("wrong"), 429).await;
        assert_eq!(locked["deadline"], s.state.millis() + ms);
        if ms == 4000 {
            s.advance(2000);
            let (blocked, _) = receive(&s, A, 1, "", Some(SECRET), 429).await;
            assert_eq!(blocked["deadline"], locked["deadline"]);
            assert_eq!(s.number("SELECT seconds FROM password_delays").await, 4);
            assert_eq!(receive(&s, A, 2, "", None, 200).await.0["deadline"], 0);
            assert_eq!(receive(&s, B, 1, "", None, 200).await.0["deadline"], 0);
            s.advance(2000);
        } else {
            s.advance(ms as u64);
        }
    }
    assert_eq!(s.number("SELECT count(*) FROM share_unlocks").await, 0);
    s.state
        .database
        .execute_unprepared("UPDATE password_delays SET seconds=2048")
        .await
        .unwrap();
    for _ in 0..2 {
        let (blocked, _) = receive(&s, A, 1, "", Some("wrong"), 429).await;
        assert_eq!(blocked["deadline"], s.state.millis() + 3_600_000);
        s.advance(3_600_000);
    }
    receive(&s, A, 1, "", Some(SECRET), 200).await;
    assert_eq!(s.number("SELECT count(*) FROM password_delays").await, 0);
    assert_eq!(
        receive(&s, A, 1, "", Some("wrong"), 429).await.0["deadline"],
        s.state.millis() + 1000
    );
}

#[tokio::test]
async fn unlock_follows_the_profile_and_share_instance_only() {
    let mut s = Site::new().await;
    force_routes(&mut s, &[A, B]);
    let old = protected(&s).await;
    protected(&s).await;
    assert_eq!(
        receive(&s, A, 1, "mylink-dev=3", None, 200).await.0["state"],
        "protected"
    );
    let (ready, cookie) = receive(&s, A, 1, "mylink-unlock-dev=fixed", Some(SECRET), 200).await;
    assert_ne!(cookie, "mylink-unlock-dev=fixed");
    assert_eq!(
        ready,
        json!({"state":"ready","file":{"name":"hidden.pdf","size":3},
        "now":s.state.millis(),"expires_ms":old["expires_ms"]})
    );
    let stored: String = s
        .row("SELECT digest FROM share_unlocks")
        .await
        .try_get_by_index(0)
        .unwrap();
    assert_eq!(
        stored,
        hex::encode(Sha256::digest(cookie.split_once('=').unwrap().1))
    );
    s.restart().await;
    assert_eq!(receive(&s, A, 2, &cookie, None, 200).await.0, ready);
    assert_eq!(
        receive(&s, B, 1, &cookie, None, 200).await.0["state"],
        "protected"
    );
    assert!(receive(&s, B, 1, &cookie, Some(SECRET), 200)
        .await
        .1
        .is_empty());
    // Another browser can also unlock A. Neither has consumed the link.
    let (_, other) = receive(&s, A, 1, "", Some(SECRET), 200).await;
    assert_ne!(cookie, other);
    s.cancel(3, &old).await;
    assert_eq!(s.number("SELECT count(*) FROM share_unlocks").await, 1);
    let missing = receive(&s, A, 1, &cookie, None, 404).await;
    s.advance(900_000);
    force_routes(&mut s, &[A]);
    let new = protected(&s).await;
    assert_ne!(old["share_id"], new["share_id"]);
    assert_eq!(
        receive(&s, A, 1, &cookie, None, 200).await.0["state"],
        "protected"
    );
    s.advance(86_400_000);
    assert_eq!(receive(&s, B, 1, &cookie, None, 404).await, missing);
    assert_eq!(receive(&s, A, 1, &cookie, Some(SECRET), 404).await, missing);
}
