use super::{AppState, Error};
use sea_orm::ConnectionTrait;
use std::{
    hash::{BuildHasher, RandomState},
    net::IpAddr,
    sync::LazyLock,
};
use tokio::sync::{Mutex, MutexGuard};

// A fixed number of locks bounds memory even for arbitrary account names.
static LOCKS: [Mutex<()>; 256] = [const { Mutex::const_new(()) }; 256];
static HASH: LazyLock<RandomState> = LazyLock::new(RandomState::new);

#[derive(Hash)]
pub(crate) struct DelayKey<'a> {
    scope: &'static str,
    ip: String,
    subject: &'a str,
}

impl<'a> DelayKey<'a> {
    pub fn login(ip: IpAddr, name: &'a str) -> Self {
        Self {
            scope: "login",
            ip: ip.to_string(),
            subject: name,
        }
    }

    pub fn share(ip: IpAddr, id: &'a str) -> Self {
        Self {
            scope: "share",
            ip: ip.to_string(),
            subject: id,
        }
    }

    pub async fn lock(&self) -> MutexGuard<'static, ()> {
        LOCKS[HASH.hash_one(self) as usize % LOCKS.len()]
            .lock()
            .await
    }

    pub async fn deadline(&self, state: &AppState) -> Result<i64, Error> {
        let row = state
            .database
            .query_one_raw(sql!(
                "SELECT deadline_ms FROM password_delays WHERE scope=? AND ip=? AND subject=?",
                self.scope,
                self.ip.as_str(),
                self.subject
            ))
            .await?;
        Ok(match row {
            Some(row) => row.try_get("", "deadline_ms")?,
            None => 0,
        })
    }

    pub async fn fail(&self, state: &AppState) -> Result<i64, Error> {
        self.fail_in(&state.database, state.millis()).await
    }

    pub(crate) async fn fail_in(&self, db: &impl ConnectionTrait, now: i64) -> Result<i64, Error> {
        let row = db
            .query_one_raw(sql!(
                "INSERT INTO password_delays VALUES(?,?,?,1,? + 1000)
             ON CONFLICT(scope,ip,subject) DO UPDATE SET
                seconds=min(3600,seconds*2), deadline_ms=? + min(3600,seconds*2)*1000
             RETURNING deadline_ms",
                self.scope,
                self.ip.as_str(),
                self.subject,
                now,
                now
            ))
            .await?
            .ok_or(Error::Internal)?;
        Ok(row.try_get("", "deadline_ms")?)
    }

    pub async fn clear(&self, db: &impl ConnectionTrait) -> Result<(), Error> {
        db.execute_raw(sql!(
            "DELETE FROM password_delays WHERE scope=? AND ip=? AND subject=?",
            self.scope,
            self.ip.as_str(),
            self.subject
        ))
        .await?;
        Ok(())
    }
}
