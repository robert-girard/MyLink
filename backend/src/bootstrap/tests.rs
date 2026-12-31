use super::*;
use argon2::{Argon2, PasswordHash, PasswordVerifier};
use sea_orm::{ConnectionTrait, DbBackend, Statement};
use std::time::SystemTime;
use tempfile::TempDir;

const USER: &str = "MYLINK_ROOT_USERNAME";
const VALUE: &str = "MYLINK_ROOT_PASSWORD";
const FILE: &str = "MYLINK_ROOT_PASSWORD_FILE";
const SECRET: &str = " synthetic password with spaces ";

async fn open(dir: &TempDir) -> AppState {
    AppState::initialize(
        &format!("sqlite://{}/identity.db?mode=rwc", dir.path().display()),
        dir.path().join("files"),
        SystemTime::now,
    )
    .await
    .unwrap()
}

async fn start(state: &AppState, vars: &[(&str, &str)]) -> Result<(), &'static str> {
    ensure_root(state, |key| {
        vars.iter()
            .find(|(name, _)| *name == key)
            .map(|(_, val)| OsString::from(val))
    })
    .await
}

async fn stored_hash(state: &AppState) -> String {
    let row = state
        .database
        .query_one_raw(Statement::from_string(
            DbBackend::Sqlite,
            "SELECT name,temporary,password_hash FROM accounts WHERE role='root'",
        ))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.try_get::<String>("", "name").unwrap(), "operator");
    assert!(!row.try_get::<bool>("", "temporary").unwrap());
    row.try_get("", "password_hash").unwrap()
}

#[tokio::test]
async fn direct_password_only_applies_once_even_after_recovery() {
    let dir = tempfile::tempdir().unwrap();
    let state = open(&dir).await;
    let initial = [(USER, "operator"), (VALUE, SECRET)];
    start(&state, &initial).await.unwrap();
    let hash = stored_hash(&state).await;
    Argon2::default()
        .verify_password(SECRET.as_bytes(), &PasswordHash::new(&hash).unwrap())
        .unwrap();
    state.database.close().await.unwrap();

    let state = open(&dir).await;
    ensure_root(&state, |_| {
        panic!("existing root must skip all bootstrap settings")
    })
    .await
    .unwrap();
    start(&state, &[(USER, "other"), (VALUE, "changed password")])
        .await
        .unwrap();
    assert_eq!(stored_hash(&state).await, hash);
    state
        .recover_root("recovered password".into())
        .await
        .unwrap();
    let recovered = stored_hash(&state).await;
    assert_ne!(hash, recovered);
    start(&state, &initial).await.unwrap();
    assert_eq!(stored_hash(&state).await, recovered);
}

#[tokio::test]
async fn mounted_file_preserves_spaces_and_can_be_removed_after_setup() {
    let dir = tempfile::tempdir().unwrap();
    let state = open(&dir).await;
    let path = dir.path().join("secret");
    let vars = [(USER, "operator"), (FILE, path.to_str().unwrap())];
    for suffix in ["", "\n", "\r\n"] {
        std::fs::write(&path, format!("{SECRET}{suffix}")).unwrap();
        assert_eq!(read_secret(&path).unwrap(), SECRET);
    }
    start(&state, &vars).await.unwrap();
    std::fs::remove_file(&path).unwrap();
    start(&state, &vars).await.unwrap();
    Argon2::default()
        .verify_password(
            SECRET.as_bytes(),
            &PasswordHash::new(&stored_hash(&state).await).unwrap(),
        )
        .unwrap();
}

#[tokio::test]
async fn invalid_bootstrap_fails_closed_and_permits_correction() {
    let dir = tempfile::tempdir().unwrap();
    let state = open(&dir).await;
    let path = dir.path().join("secret");
    let file = (FILE, path.to_str().unwrap());
    let name = (USER, "operator");
    for vars in [
        vec![],
        vec![name],
        vec![(VALUE, SECRET)],
        vec![(USER, " bad"), (VALUE, SECRET)],
        vec![name, (VALUE, "short")],
        vec![name, file],
        vec![name, file, (VALUE, SECRET)],
    ] {
        let error = start(&state, &vars).await.unwrap_err();
        assert!(!error.contains(SECRET));
    }
    for bytes in [
        vec![],
        vec![0xff],
        vec![b'a'; 1025],
        b"multi-line\npassword".to_vec(),
    ] {
        std::fs::write(&path, bytes).unwrap();
        assert!(start(&state, &[name, file]).await.is_err());
    }
    assert!(!state.has_root().await.unwrap());
    start(&state, &[name, (VALUE, SECRET)]).await.unwrap();
}
