//! As campanhas na conta, para o Kotlin: um pedido por nome. A rede roda fora da trava de `APP`.

use cantinho_app::{Cloud, Error, Keep};
use cantinho_cloud::AccountState;
use cantinho_core::{error::ErrorCode, id::Id};
use serde_json::{json, Value};

use crate::{account::accounts, call, lock, parse_id, INVALID};

fn run(action: &str, campaign: &str, arg: &str) -> Result<Value, Error> {
    let cloud: Cloud = lock().as_ref().ok_or(INVALID)?.app.cloud();
    let accounts = accounts().ok_or(Error::Engine(ErrorCode::Storage))?;
    if action == "sync" && !matches!(accounts.state(), AccountState::SignedIn { .. }) {
        cloud.signed_out();
        return Ok(Value::Null);
    }
    let remote = accounts.remote()?;
    if action == "sync" {
        cloud.sync(&*remote)?;
        return Ok(Value::Null);
    }
    let id: Id = parse_id(campaign)?;
    match action {
        "send" => cloud.send(&*remote, id)?,
        "download" => cloud.download(&*remote, id)?,
        "resolve" => {
            let keep: Keep = serde_json::from_value(json!(arg)).map_err(|_| INVALID)?;
            cloud.resolve(&*remote, id, keep)?;
        }
        // primeiro a nuvem: se ela não responder, a campanha continua aqui
        "delete" => {
            cloud.delete(&*remote, id)?;
            lock().as_mut().ok_or(INVALID)?.app.delete(id)?;
        }
        _ => return Err(INVALID),
    }
    Ok(Value::Null)
}

pub fn cloud(action: &str, campaign: &str, arg: &str) -> String {
    call(|| run(action, campaign, arg))
}
