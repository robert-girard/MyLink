use serde_json::Value;
use std::{
    collections::HashSet,
    fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

fn service(dir: &std::path::Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_backend"));
    cmd.current_dir(dir)
        .env_clear()
        .env("RUST_LOG", "trace")
        .env("MYLINK_ROOT_USERNAME", "PrivateOperator")
        .env("MYLINK_ROOT_PASSWORD", "PrivatePasswordSynthetic");
    cmd
}

#[test]
fn startup_errors_never_format_db_or_config_input() {
    let dir = tempfile::tempdir().unwrap();
    let output = service(dir.path())
        .env("MYLINK_DATABASE_URL", "PrivateInvalidURL")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stderr.is_empty());
    let file = fs::read(dir.path().join("data/logs/mylink.jsonl")).unwrap();
    assert_eq!(file, output.stdout);
    let line = String::from_utf8(output.stdout).unwrap();
    assert!(!line.contains("Private"));
    assert_eq!(
        serde_json::from_str::<Value>(&line).unwrap()["operation"],
        "storage.open"
    );
}

#[test]
fn disabling_file_logs_keeps_stdout_and_creates_no_log_directory() {
    let dir = tempfile::tempdir().unwrap();
    let output = service(dir.path())
        .env("MYLINK_LOG_FILES", "false")
        .env("MYLINK_DATABASE_URL", "PrivateInvalidURL")
        .output()
        .unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&output.stdout).unwrap()["operation"],
        "storage.open"
    );
    assert!(!dir.path().join("data/logs").exists());
}

#[test]
fn unavailable_log_file_warns_without_hiding_the_original_event() {
    let dir = tempfile::tempdir().unwrap();
    // A directory at the file path fails even when running tests as root.
    fs::create_dir_all(dir.path().join("data/logs/mylink.jsonl")).unwrap();
    let output = service(dir.path())
        .env("MYLINK_DATABASE_URL", "PrivateInvalidURL")
        .output()
        .unwrap();
    assert!(output.stderr.is_empty());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(!stdout.contains("Private"));
    let events: Vec<Value> = stdout
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert!(events.iter().any(|e| e["operation"] == "storage.open"));
    assert!(events
        .iter()
        .any(|e| e["operation"] == "logs.write" && e["level"] == "WARN"));
}

#[test]
fn both_outputs_only_have_allowed_fields_even_for_rejections_and_fallback() {
    let dir = tempfile::tempdir().unwrap();
    let address = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    let mut child = service(dir.path())
        .env("MYLINK_LISTEN_ADDRESS", address.to_string())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let cases = [
        ("GET", "/api/health?PrivateQuery", "health", 200),
        ("GET", "/PrivateRoute/PrivateFilename", "http.fallback", 404),
        ("POST", "/api/logout", "session.logout", 403),
        ("GET", "/api/accounts", "account.list", 401),
        ("PrivateMethod", "/api/health", "health", 403),
    ];
    let until = Instant::now() + Duration::from_secs(30);
    let mut responses = vec![];
    for (method, path, _, _) in cases {
        let mut socket = loop {
            if let Ok(s) = TcpStream::connect(address) {
                break s;
            }
            if Instant::now() > until || child.try_wait().unwrap().is_some() {
                let _ = child.kill();
                let _ = child.wait();
                panic!("Server failed to start");
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let body = "PrivateReference";
        write!(socket,"{method} {path} HTTP/1.1\r\nHost: localhost\r\nCookie: PrivateCookie\r\nAuthorization: PrivateToken\r\nReferer: PrivateLink\r\nX-Request-ID: PrivateId\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
        let mut response = String::new();
        socket.read_to_string(&mut response).unwrap();
        responses.push(response);
    }
    // The file writer is asynchronous. Wait for complete records before killing the server.
    let file = dir.path().join("data/logs/mylink.jsonl");
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if fs::read_to_string(&file).is_ok_and(|s| s.matches('\n').count() > cases.len()) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    child.kill().unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.stderr.is_empty());
    assert_eq!(fs::read(file).unwrap(), output.stdout);
    let logs = String::from_utf8(output.stdout).unwrap();
    assert!(!logs.contains("Private"));
    let mut events = logs
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap());
    assert_eq!(events.next().unwrap()["result"], "listening");
    let mut ids = HashSet::new();
    for ((method, _, operation, status), response) in cases.into_iter().zip(responses) {
        assert!(response.starts_with(&format!("HTTP/1.1 {status} ")));
        let event = events.next().unwrap();
        assert_eq!(event.as_object().unwrap().len(), 8);
        assert_eq!(
            event["method"],
            if method == "PrivateMethod" {
                "OTHER"
            } else {
                method
            }
        );
        assert_eq!(event["operation"], operation);
        assert_eq!(event["status"], status);
        assert!(event["duration_ms"].is_u64());
        assert!(event["time_ms"].is_u64());
        assert!(ids.insert(event["request_id"].as_str().unwrap().to_string()));
    }
    assert!(events.next().is_none());
}
