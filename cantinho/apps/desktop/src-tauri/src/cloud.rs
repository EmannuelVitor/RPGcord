//! As campanhas na conta: comandos da tela e a sincronização em segundo plano.

use std::{thread, time::Duration};

use cantinho_app::{App, Cloud, Error, Keep};
use cantinho_cloud::{AccountState, Remote};
use cantinho_core::id::Id;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::{account::Account, with, Shared};

/// De quantos em quantos segundos conferir a nuvem.
const EVERY_SECS: u32 = 15;

pub fn keep_in_sync(window: AppHandle) {
    thread::spawn(move || {
        let Ok(cloud) = with(&window.state::<Shared>(), |app| Ok(app.cloud())) else {
            return;
        };
        let accounts = window.state::<Account>().accounts();
        let mut user: Option<String> = None;
        let mut wait = 0;
        loop {
            let now = match accounts.state() {
                AccountState::SignedIn { profile, .. } => Some(profile.id),
                _ => None,
            };
            if now != user {
                user = now;
                wait = 0;
                cloud.signed_out();
                let _ = with(&window.state::<Shared>(), |app| {
                    app.set_tables(&[]);
                    Ok(())
                });
                let _ = window.emit("changed", ());
            }
            if user.is_some() && wait == 0 {
                wait = EVERY_SECS;
                // o acesso pode ter mudado; sem internet vale o que já se sabia
                let _ = accounts.check_access();
                let _ = window.emit("account-changed", ());
                // sem internet ou com um problema numa campanha, a próxima volta tenta de novo
                if let Ok(remote) = accounts.remote() {
                    if let Err(error) = cloud.sync(&*remote) {
                        eprintln!("cantinho: sincronização: {error:?}");
                    }
                }
                // a consulta é feita antes de prender o App
                if let Ok(mine) = accounts.tables().and_then(|tables| tables.mine()) {
                    let _ = with(&window.state::<Shared>(), |app| {
                        app.set_tables(&mine);
                        Ok(())
                    });
                }
                let _ = window.emit("changed", ());
            }
            wait = wait.saturating_sub(1);
            thread::sleep(Duration::from_secs(1));
        }
    });
}

fn run(
    app: &State<Shared>,
    account: &State<Account>,
    act: impl FnOnce(&Cloud, &dyn Remote) -> Result<(), Error>,
) -> Result<(), Error> {
    let cloud = with(app, |app: &mut App| Ok(app.cloud()))?;
    let remote = account.accounts().remote()?;
    act(&cloud, &*remote)
}

#[tauri::command(async)]
pub fn send_to_cloud(
    app: State<Shared>,
    account: State<Account>,
    campaign: Id,
) -> Result<(), Error> {
    run(&app, &account, |cloud, remote| cloud.send(remote, campaign))
}

#[tauri::command(async)]
pub fn download(app: State<Shared>, account: State<Account>, campaign: Id) -> Result<(), Error> {
    run(&app, &account, |cloud, remote| {
        cloud.download(remote, campaign)
    })
}

#[tauri::command(async)]
pub fn resolve(
    app: State<Shared>,
    account: State<Account>,
    campaign: Id,
    keep: Keep,
) -> Result<(), Error> {
    run(&app, &account, |cloud, remote| {
        cloud.resolve(remote, campaign, keep)
    })
}

/// Primeiro a nuvem: se ela não responder, a campanha continua aqui.
#[tauri::command(async)]
pub fn delete_everywhere(
    app: State<Shared>,
    account: State<Account>,
    campaign: Id,
) -> Result<(), Error> {
    run(&app, &account, |cloud, remote| {
        cloud.delete(remote, campaign)
    })?;
    with(&app, |app| app.delete(campaign))
}
