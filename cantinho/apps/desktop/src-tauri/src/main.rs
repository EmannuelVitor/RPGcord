//! A janela do aplicativo: repassa os pedidos ao `cantinho-app` e avisa a tela quando algo muda.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod account;
mod cloud;
mod link;
mod online;

use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use cantinho_app::{App, AppState, Catalog, Error};
use cantinho_core::{
    error::ErrorCode,
    id::{Id, PlayerId},
    map::ImageRef,
};
use cantinho_lan::{local_address, Notify};
use serde_json::Value;
use tauri::{
    ipc::{InvokeBody, Request, Response},
    AppHandle, Emitter, Manager, State,
};
use tauri_plugin_dialog::DialogExt;

/// O aplicativo, ou o motivo de não ter aberto.
type Shared = Result<Mutex<App>, Error>;

/// A cópia escolhida que espera confirmação para substituir uma campanha.
#[derive(Default)]
struct Chosen(Mutex<Option<Vec<u8>>>);

const STORAGE: Error = Error::Engine(ErrorCode::Storage);

fn with<T>(
    app: &State<Shared>,
    act: impl FnOnce(&mut App) -> Result<T, Error>,
) -> Result<T, Error> {
    let app = app.as_ref().map_err(|error| *error)?;
    let mut app = app.lock().map_err(|_| STORAGE)?;
    act(&mut app)
}

#[tauri::command]
fn state(app: State<Shared>, selected: Option<Id>) -> Result<AppState, Error> {
    with(&app, |app| app.state(selected))
}

#[tauri::command]
fn catalog() -> Catalog {
    cantinho_app::catalog()
}

#[tauri::command]
fn set_name(app: State<Shared>, name: String) -> Result<(), Error> {
    with(&app, |app| app.set_name(&name))
}

#[tauri::command]
fn create_campaign(app: State<Shared>, name: String, description: String) -> Result<Id, Error> {
    with(&app, |app| app.create_campaign(&name, &description))
}

#[tauri::command]
fn execute(app: State<Shared>, campaign: Id, command: Value) -> Result<(), Error> {
    with(&app, |app| app.execute(campaign, command))
}

#[tauri::command]
fn save_note(app: State<Shared>, campaign: Id, note: Value) -> Result<(), Error> {
    with(&app, |app| app.save_note(campaign, note))
}

#[tauri::command]
fn delete(app: State<Shared>, campaign: Id) -> Result<(), Error> {
    with(&app, |app| app.delete(campaign))
}

/// Fora da linha da janela: espera o mestre confirmar a saída.
#[tauri::command(async)]
fn leave(app: State<Shared>, campaign: Id) -> Result<(), Error> {
    with(&app, |app| app.leave(campaign))
}

#[tauri::command]
fn open_network(app: State<Shared>, campaign: Id) -> Result<(), Error> {
    with(&app, |app| app.open_network(campaign, local_address()))
}

#[tauri::command]
fn forget_port(app: State<Shared>, campaign: Id) -> Result<(), Error> {
    with(&app, |app| app.forget_port(campaign))
}

#[tauri::command]
fn join(app: State<Shared>, code: String) -> Result<(), Error> {
    with(&app, |app| app.join(&code))
}

#[tauri::command]
fn reconnect(app: State<Shared>, campaign: Id) -> Result<(), Error> {
    with(&app, |app| app.reconnect(campaign))
}

#[tauri::command]
fn disconnect(app: State<Shared>) -> Result<(), Error> {
    with(&app, |app| {
        app.disconnect();
        Ok(())
    })
}

#[tauri::command]
fn accept(app: State<Shared>, id: PlayerId) -> Result<(), Error> {
    with(&app, |app| app.accept(id))
}

#[tauri::command]
fn reject(app: State<Shared>, id: PlayerId) -> Result<(), Error> {
    with(&app, |app| app.reject(id))
}

/// Os bytes vêm crus no corpo; as medidas, nos cabeçalhos.
#[tauri::command]
fn add_image(app: State<Shared>, request: Request) -> Result<ImageRef, Error> {
    const INVALID: Error = Error::Engine(ErrorCode::Invalid);
    let side = |name| {
        let value = request.headers().get(name)?;
        value.to_str().ok()?.parse::<u16>().ok()
    };
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err(INVALID);
    };
    let (width, height) = side("width").zip(side("height")).ok_or(INVALID)?;
    with(&app, |app| app.add_image(bytes, width, height))
}

/// Vazio enquanto a imagem não chegou.
#[tauri::command]
fn image(app: State<Shared>, hash: String) -> Result<Response, Error> {
    with(&app, |app| {
        Ok(Response::new(app.image(&hash).unwrap_or_default()))
    })
}

// os diálogos de arquivo esperam a pessoa, então ficam fora da linha da janela

#[tauri::command(async)]
fn export_backup(window: AppHandle, app: State<Shared>, campaign: Id) -> Result<(), Error> {
    let bytes = with(&app, |app| app.backup(campaign))?;
    save_file(&window, "Cópia do Cantinho", "cantinho-copia.json", bytes)
}

#[tauri::command(async)]
fn export_template(window: AppHandle, app: State<Shared>, campaign: Id) -> Result<(), Error> {
    let bytes = with(&app, |app| app.template_file(campaign))?;
    save_file(&window, "Modelo de ficha", "modelo-de-ficha.json", bytes)
}

/// Pergunta onde salvar; desistir não é erro.
fn save_file(window: &AppHandle, kind: &str, name: &str, bytes: Vec<u8>) -> Result<(), Error> {
    let chosen = window
        .dialog()
        .file()
        .add_filter(kind, &["json"])
        .set_file_name(name)
        .blocking_save_file();
    match chosen.map(|file| file.into_path()) {
        Some(Ok(path)) => fs::write(path, bytes).map_err(|_| STORAGE),
        Some(Err(_)) => Err(STORAGE),
        None => Ok(()),
    }
}

#[tauri::command(async)]
fn pick_backup(
    window: AppHandle,
    app: State<Shared>,
    chosen: State<Chosen>,
) -> Result<&'static str, Error> {
    let file = window
        .dialog()
        .file()
        .add_filter("Cópia do Cantinho", &["json"])
        .blocking_pick_file();
    let Some(file) = file else {
        return Ok("cancelled");
    };
    let bytes = file
        .into_path()
        .ok()
        .and_then(|path| fs::read(path).ok())
        .ok_or(STORAGE)?;
    match with(&app, |app| app.restore(&bytes, false)) {
        Ok(_) => Ok("restored"),
        Err(Error::Exists) => {
            *chosen.0.lock().map_err(|_| STORAGE)? = Some(bytes);
            Ok("exists")
        }
        Err(error) => Err(error),
    }
}

#[tauri::command]
fn confirm_restore(app: State<Shared>, chosen: State<Chosen>) -> Result<(), Error> {
    let bytes = chosen.0.lock().map_err(|_| STORAGE)?.take();
    let bytes = bytes.ok_or(Error::Engine(ErrorCode::NotFound))?;
    with(&app, |app| app.restore(&bytes, true).map(drop))
}

// Compatibilidade com as primeiras versões do Cantinho, sem mover nem copiar perfis.
const LEGACY_ID: &str = "app.yoru.cantinho";

fn existing_profile(dir: &std::path::Path) -> bool {
    ["identity.key", "config.json", "dados"]
        .iter()
        .any(|name| dir.join(name).exists())
}

fn data_dir(window: &AppHandle) -> Option<PathBuf> {
    #[cfg(debug_assertions)]
    if let Some(dir) = std::env::var_os("CANTINHO_DADOS") {
        return Some(dir.into());
    }
    let current = window.path().app_data_dir().ok()?;
    let previous = current.with_file_name(LEGACY_ID);
    if !existing_profile(&current) && existing_profile(&previous) {
        return Some(previous);
    }
    Some(current)
}

fn main() {
    let builder = tauri::Builder::default();
    // o link de convite chega à janela já aberta; ao desenvolver, duas janelas são de propósito
    #[cfg(not(debug_assertions))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| {
        if let Some(main) = app.get_webview_window("main") {
            let _ = main.set_focus();
        }
    }));
    builder
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let window = app.handle().clone();
            let dir = data_dir(&window);
            let legacy = dir.as_ref().is_some_and(|path| path.ends_with(LEGACY_ID));
            let notify: Notify = Arc::new(move || {
                let _ = window.emit("changed", ());
            });
            let opened: Shared = match dir {
                Some(dir) => App::open(dir, notify).map(Mutex::new),
                None => Err(STORAGE),
            };
            app.manage(opened);
            app.manage(Chosen::default());
            app.manage(account::Account::open(app.handle().clone(), legacy));
            cloud::keep_in_sync(app.handle().clone());
            link::listen(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            state,
            catalog,
            set_name,
            create_campaign,
            execute,
            save_note,
            delete,
            leave,
            open_network,
            forget_port,
            join,
            reconnect,
            disconnect,
            accept,
            reject,
            export_backup,
            export_template,
            pick_backup,
            confirm_restore,
            add_image,
            image,
            account::account_state,
            account::sign_in,
            account::cancel_sign_in,
            account::sign_out,
            account::redeem_invite,
            account::new_app_invite,
            account::people,
            account::set_can_invite,
            account::delete_account,
            cloud::send_to_cloud,
            cloud::download,
            cloud::resolve,
            cloud::delete_everywhere,
            link::take_link,
            online::open_online,
            online::invite,
            online::join_online,
            online::reconnect_online,
            online::remove_member,
            online::blocked,
            online::unblock
        ])
        .run(tauri::generate_context!())
        .expect("janela do Cantinho");
}
