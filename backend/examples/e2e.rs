//! One isolated application per Playwright test. Only the parent process can
//! advance the clock, by writing elapsed milliseconds to stdin.
use std::{
    sync::{Arc, Mutex},
    time::{Duration, SystemTime},
};

use backend::AppState;
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    net::TcpListener,
};

#[tokio::main(worker_threads = 2)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let db = root.path().join("mylink.db");
    let time = Arc::new(Mutex::new(SystemTime::now()));
    let clock = time.clone();
    let state = AppState::initialize(
        &format!("sqlite://{}?mode=rwc", db.display()),
        root.path().join("files"),
        move || *clock.lock().unwrap(),
    )
    .await?;
    state
        .init_root("operator", "synthetic operator password".into())
        .await
        .expect("initialize test operator");
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    println!("http://{}", listener.local_addr()?);

    let app = state.clone().router("../frontend/dist");
    let mut input = BufReader::new(tokio::io::stdin()).lines();
    tokio::select! {
        result = axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()) => result?,
        result = async {
            while let Some(line) = input.next_line().await? {
                *time.lock().unwrap() += Duration::from_millis(line.parse()?);
                println!("{}", state.now().duration_since(SystemTime::UNIX_EPOCH)?.as_millis());
            }
            Ok::<_, Box<dyn std::error::Error>>(())
        } => result?,
    }
    state.database.close().await?;
    Ok(())
}
