//! A mesa pela internet: comandos da tela. Todos falam com o servidor, fora da linha da janela.

use std::sync::Arc;

use cantinho_app::{Error, Internet};
use cantinho_cloud::Blocked;
use cantinho_core::id::{Id, PlayerId};
use tauri::State;

use crate::{account::Account, with, Shared};

pub fn net(account: &Account) -> Arc<dyn Internet> {
    Arc::new(account.accounts())
}

#[tauri::command(async)]
pub fn open_online(app: State<Shared>, account: State<Account>, campaign: Id) -> Result<(), Error> {
    let net = net(&account);
    with(&app, |app| app.open_online(&net, campaign))
}

#[tauri::command(async)]
pub fn invite(
    app: State<Shared>,
    account: State<Account>,
    campaign: Id,
    fresh: bool,
) -> Result<String, Error> {
    let net = net(&account);
    with(&app, |app| app.invite(&net, campaign, fresh))
}

#[tauri::command(async)]
pub fn join_online(app: State<Shared>, account: State<Account>, code: String) -> Result<(), Error> {
    let net = net(&account);
    with(&app, |app| app.join_online(&net, &code))
}

#[tauri::command(async)]
pub fn reconnect_online(
    app: State<Shared>,
    account: State<Account>,
    campaign: Id,
) -> Result<(), Error> {
    let net = net(&account);
    with(&app, |app| app.reconnect_online(&net, campaign))
}

#[tauri::command(async)]
pub fn remove_member(
    app: State<Shared>,
    account: State<Account>,
    campaign: Id,
    player: PlayerId,
    block: bool,
) -> Result<(), Error> {
    let net = net(&account);
    with(&app, |app| app.remove_member(&net, campaign, player, block))
}

#[tauri::command(async)]
pub fn blocked(account: State<Account>, campaign: Id) -> Result<Vec<Blocked>, Error> {
    Ok(account
        .accounts()
        .tables()?
        .blocked(&campaign.to_string())?)
}

#[tauri::command(async)]
pub fn unblock(account: State<Account>, campaign: Id, id: String) -> Result<(), Error> {
    let tables = account.accounts().tables()?;
    Ok(tables.unblock(&campaign.to_string(), &id)?)
}
