//! As campanhas na conta e as mesas pela internet, para o Kotlin: um pedido por nome. A rede roda fora da trava de `APP`.

use std::sync::Arc;

use cantinho_app::{App, Cloud, Error, Internet, Keep};
use cantinho_cloud::AccountState;
use cantinho_core::{
    error::ErrorCode,
    id::{Id, PlayerId},
};
use serde_json::{json, Value};

use crate::{account::accounts, call, lock, parse_id, INVALID};

fn with<T>(act: impl FnOnce(&mut App) -> Result<T, Error>) -> Result<T, Error> {
    act(&mut lock().as_mut().ok_or(INVALID)?.app)
}

fn run(action: &str, campaign: &str, arg: &str) -> Result<Value, Error> {
    let cloud: Cloud = lock().as_ref().ok_or(INVALID)?.app.cloud();
    let accounts = accounts().ok_or(Error::Engine(ErrorCode::Storage))?;
    if action == "sync" && !matches!(accounts.state(), AccountState::SignedIn { .. }) {
        cloud.signed_out();
        with(|app| {
            app.set_tables(&[]);
            Ok(())
        })?;
        return Ok(Value::Null);
    }
    if action == "sync" {
        // o acesso pode ter mudado; sem internet vale o que já se sabia
        let _ = accounts.check_access();
    }
    let remote = accounts.remote()?;
    if action == "sync" {
        cloud.sync(&*remote)?;
        let mine = accounts.tables()?.mine()?;
        with(|app| {
            app.set_tables(&mine);
            Ok(())
        })?;
        return Ok(Value::Null);
    }
    let net: Arc<dyn Internet> = Arc::new(accounts.clone());
    // o convite é o único pedido que ainda não sabe de qual campanha é
    if action == "join_online" {
        with(|app| app.join_online(&net, arg))?;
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
        "open_online" => with(|app| app.open_online(&net, id))?,
        "reconnect_online" => with(|app| app.reconnect_online(&net, id))?,
        "invite" => return Ok(json!(with(|app| app.invite(&net, id, arg == "fresh"))?)),
        "remove" | "block" => {
            let player: PlayerId = parse_id(arg)?;
            with(|app| app.remove_member(&net, id, player, action == "block"))?;
        }
        "blocked" => {
            let blocked = accounts.tables()?.blocked(campaign)?;
            return serde_json::to_value(blocked).map_err(|_| INVALID);
        }
        "unblock" => accounts.tables()?.unblock(campaign, arg)?,
        _ => return Err(INVALID),
    }
    Ok(Value::Null)
}

pub fn cloud(action: &str, campaign: &str, arg: &str) -> String {
    call(|| run(action, campaign, arg))
}
