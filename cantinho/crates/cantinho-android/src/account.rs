//! A conta, para o Kotlin: um pedido por nome, com a resposta JSON de sempre.
//! Fora da trava de `APP`: as chamadas de rede não podem parar a mesa.

use std::sync::{Arc, Mutex, PoisonError};

use cantinho_cloud::{Accounts, CloudError, FileSecrets};
use serde_json::{json, Value};

const REDIRECT: &str = "app.cantinho://auth";

static ACCOUNTS: Mutex<Option<Arc<Accounts>>> = Mutex::new(None);

/// As contas, depois de abertas.
pub(crate) fn accounts() -> Option<Arc<Accounts>> {
    ACCOUNTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

fn run(action: &str, arg: &str) -> Result<Value, CloudError> {
    let mut slot = ACCOUNTS.lock().unwrap_or_else(PoisonError::into_inner);
    if action == "open" {
        // uma vez por processo: girar a tela não troca quem está no meio de um login
        slot.get_or_insert_with(|| {
            Arc::new(Accounts::open(Box::new(FileSecrets::new(arg.into()))))
        });
        return Ok(Value::Null);
    }
    let accounts = slot.clone().ok_or(CloudError::Storage)?;
    drop(slot);
    match action {
        "state" => return serde_json::to_value(accounts.state()).map_err(|_| CloudError::Storage),
        "begin" => {
            let provider = serde_json::from_value(json!(arg)).map_err(|_| CloudError::Rejected)?;
            return accounts.begin(provider, REDIRECT).map(Value::String);
        }
        "finish" => {
            accounts.finish(arg)?;
            accounts.check_access()?;
        }
        "cancel" => accounts.cancel(),
        "resume" => {
            accounts.resume()?;
            accounts.check_access()?;
        }
        // sem conta o app fecha: a mesa aberta também
        "sign_out" => {
            crate::disconnect();
            accounts.sign_out()?;
        }
        "redeem" => accounts.redeem(arg)?,
        "new_invite" => return accounts.new_app_invite().map(Value::String),
        "people" => {
            let people = accounts.people()?;
            return serde_json::to_value(people).map_err(|_| CloudError::Storage);
        }
        "allow" | "deny" => accounts.set_can_invite(arg, action == "allow")?,
        "delete" => accounts.delete_account()?,
        _ => return Err(CloudError::Rejected),
    }
    Ok(Value::Null)
}

pub fn account(action: &str, arg: &str) -> String {
    let reply = match std::panic::catch_unwind(|| run(action, arg)) {
        Ok(Ok(value)) => json!({ "ok": value }),
        Ok(Err(error)) => json!({ "err": error }),
        Err(_) => json!({ "err": CloudError::Storage }),
    };
    reply.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finish_without_begin_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        account("open", dir.path().to_str().unwrap());
        let reply = account("finish", "app.cantinho://auth?nonce=x&code=y");
        // compilado sem servidor, a recusa é `not_configured`
        assert!(
            reply == r#"{"err":"login_rejected"}"# || reply == r#"{"err":"not_configured"}"#,
            "{reply}"
        );
    }
}
