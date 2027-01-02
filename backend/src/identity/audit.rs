//! Construct audit values from typed actions, never request strings or account names.
use super::{session::Account, AppState, Error};
use axum::http::HeaderMap;
use sea_orm::{ConnectionTrait, DatabaseTransaction, TransactionTrait};

#[derive(Clone, Copy)]
pub(crate) enum Action {
    ReadSettings,
    Settings,
    Setting(&'static str, i64, i64),
    Cancel(Option<[u8; 32]>),
    Initialize(i64),
    Recover(i64),
    List,
    ReadAudit,
    ReadPolicy,
    SetPolicy(Option<(i64, i64)>),
    Create(Option<i64>),
    Reset(i64),
    Promote(i64),
    ChangeRole(i64),
    Demote(i64),
    Remove(i64),
}

impl Action {
    fn fields(self) -> (&'static str, String) {
        let (action, id) = match self {
            Self::ReadSettings => return ("storage.read", "storage".into()),
            Self::Settings => return ("storage.update", "storage".into()),
            Self::Setting(key, _, _) => return ("storage.update", key.into()),
            Self::Cancel(id) => {
                return (
                    "share.cancel",
                    id.map(hex::encode).unwrap_or_else(|| "shares".into()),
                )
            }
            Self::Initialize(id) => ("root.initialize", id),
            Self::Recover(id) => ("root.recover", id),
            Self::ReadAudit => return ("audit.list", "audit".into()),
            Self::ReadPolicy => return ("audit.policy.read", "retention".into()),
            Self::SetPolicy(_) => return ("audit.policy.update", "retention".into()),
            Self::List => return ("account.list", "accounts".into()),
            Self::Create(None) => return ("account.create", "accounts".into()),
            Self::Create(Some(id)) => ("account.create", id),
            Self::Reset(id) => ("account.reset", id),
            Self::Promote(id) => ("account.promote", id),
            Self::ChangeRole(id) => ("account.role", id),
            Self::Demote(id) => ("account.demote", id),
            Self::Remove(id) => ("account.remove", id),
        };
        (action, format!("account/{id}"))
    }
}

impl AppState {
    pub(crate) async fn append_audit(
        &self,
        db: &impl ConnectionTrait,
        actor: Option<&Account>,
        action: Action,
        denied: bool,
    ) -> Result<(), Error> {
        let (name, target) = action.fields();
        let (previous, new) = match action {
            Action::SetPolicy(Some((old, days))) if !denied => (Some(old), Some(days)),
            _ => (None, None),
        };
        let (previous_value, new_value) = match action {
            Action::Setting(_, old, new) if !denied => (Some(old), Some(new)),
            _ => (None, None),
        };
        let role = match actor {
            Some(account) => account.role.as_str(),
            None if denied => "anonymous",
            None => "operator",
        };
        let result = if denied { "denied" } else { "success" };
        let row = db
            .execute_raw(sql!(
                "INSERT INTO audit_events(time_ms,actor_id,actor_role,action,target,result,previous_days,new_days,previous_value,new_value)
             VALUES(?,?,?,?,?,?,?,?,?,?)",
                self.millis(),
                actor.map(|a| a.id),
                role,
                name,
                target,
                result, previous, new, previous_value, new_value
            ))
            .await?;
        if row.rows_affected() != 1 {
            return Err(Error::Database);
        }
        Ok(())
    }

    pub(super) async fn commit_action(
        &self,
        tx: DatabaseTransaction,
        actor: Option<&Account>,
        action: Action,
    ) -> Result<(), Error> {
        self.append_audit(&tx, actor, action, false).await?;
        tx.commit().await?;
        Ok(())
    }

    pub(super) async fn deny_action(
        &self,
        tx: DatabaseTransaction,
        actor: Option<&Account>,
        action: Action,
    ) -> Result<Error, Error> {
        tx.rollback().await?;
        self.append_audit(&self.database, actor, action, true)
            .await?;
        Ok(if actor.is_some() {
            Error::Forbidden
        } else {
            Error::Unauthorized
        })
    }

    pub(crate) async fn authorize_admin(
        &self,
        headers: &HeaderMap,
        action: Action,
        write: bool,
    ) -> Result<(DatabaseTransaction, Account), Error> {
        let tx = if write {
            self.write_transaction().await?
        } else {
            self.database.begin().await?
        };
        let actor = match self.actor(&tx, headers).await {
            Ok(actor) => actor,
            Err(Error::Unauthorized) => return Err(self.deny_action(tx, None, action).await?),
            Err(e) => return Err(e),
        };
        let root_only = matches!(
            action,
            Action::ReadAudit | Action::ReadPolicy | Action::SetPolicy(_)
        );
        let permitted = actor.role == "root" || (!root_only && actor.role == "admin");
        if actor.temporary || !permitted {
            return Err(self.deny_action(tx, Some(&actor), action).await?);
        }
        Ok((tx, actor))
    }
}
