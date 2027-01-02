use argon2::{password_hash::SaltString, Argon2, PasswordHasher};
use rand_core::OsRng;
use sea_orm::{ConnectionTrait, DatabaseTransaction};
use tokio::sync::Semaphore;

use super::Error;

// Bound Argon2 memory use, even when a request is cancelled mid-hash.
static WORKERS: Semaphore = Semaphore::const_new(4);

async fn compute<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Result<T, Error> {
    let permit = WORKERS.acquire().await.map_err(|_| Error::Internal)?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        work()
    })
    .await
    .map_err(|_| Error::Internal)
}

pub fn validate_password(secret: &str) -> Result<(), &'static str> {
    if secret.len() > 1024 {
        return Err("Password too long. Use at most 1024 UTF-8 bytes.");
    }
    if secret.chars().count() < 15 {
        return Err("Password too short. Use at least 15 characters.");
    }
    Ok(())
}

pub(super) async fn hash(secret: String) -> Result<String, Error> {
    validate_password(&secret).map_err(|_| Error::Invalid)?;
    hash_share(secret).await
}

pub(crate) async fn hash_share(secret: String) -> Result<String, Error> {
    if secret.is_empty() || secret.len() > 1024 {
        return Err(Error::Invalid);
    }
    compute(move || {
        Argon2::default()
            .hash_password(secret.as_bytes(), &SaltString::generate(&mut OsRng))
            .map(|hash| hash.to_string())
            .map_err(|_| Error::Internal)
    })
    .await?
}

pub(super) async fn replace(
    tx: &DatabaseTransaction,
    id: i64,
    hash: String,
    temporary: bool,
) -> Result<(), Error> {
    tx.execute_raw(sql!(
        "UPDATE accounts SET password_hash=?, temporary=? WHERE id=?",
        hash,
        temporary,
        id
    ))
    .await?;
    tx.execute_raw(sql!("DELETE FROM sessions WHERE account_id=?", id))
        .await?;
    Ok(())
}

pub(super) async fn verify(secret: String, hash: Option<String>) -> Result<bool, Error> {
    use argon2::{PasswordHash, PasswordVerifier};
    compute(move || {
        let Some(hash) = hash else {
            // Unknown accounts still pay the cost of a password check.
            let _ = Argon2::default()
                .hash_password(secret.as_bytes(), &SaltString::generate(&mut OsRng));
            return Ok(false);
        };
        let parsed = PasswordHash::new(&hash).map_err(|_| Error::Internal)?;
        Ok(Argon2::default()
            .verify_password(secret.as_bytes(), &parsed)
            .is_ok())
    })
    .await?
}

pub(crate) fn random() -> String {
    use rand_core::RngCore;
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}
