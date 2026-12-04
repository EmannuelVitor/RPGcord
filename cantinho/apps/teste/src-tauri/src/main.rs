//! Janela da bancada de testes. Toda a lógica está em `cantinho-lab` e no núcleo.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Mutex;

use cantinho_lab::Lab;
use serde_json::Value;
use tauri::{Manager, State};

type Shared = Mutex<Lab>;

/// Roda uma ação na bancada e devolve o estado novo para a tela.
fn with(
    lab: State<Shared>,
    act: impl FnOnce(&mut Lab) -> Result<(), String>,
) -> Result<Value, String> {
    let mut lab = lab.lock().map_err(|_| "storage".to_string())?;
    act(&mut lab)?;
    Ok(lab.state())
}

#[tauri::command]
fn state(lab: State<Shared>) -> Result<Value, String> {
    with(lab, |_| Ok(()))
}

#[tauri::command]
fn execute(lab: State<Shared>, who: String, command: Value) -> Result<Value, String> {
    with(lab, |lab| lab.execute(&who, command))
}

#[tauri::command(rename_all = "snake_case")]
fn save_note(
    lab: State<Shared>,
    who: String,
    content: String,
    with_gm: bool,
    people: Vec<String>,
) -> Result<Value, String> {
    with(lab, |lab| lab.note(&who, &content, with_gm, &people))
}

#[tauri::command]
fn set_online(lab: State<Shared>, who: String, online: bool) -> Result<Value, String> {
    with(lab, |lab| lab.set_online(&who, online))
}

#[tauri::command]
fn backup(lab: State<Shared>) -> Result<Value, String> {
    with(lab, Lab::backup)
}

#[tauri::command]
fn restore(lab: State<Shared>) -> Result<Value, String> {
    with(lab, Lab::restore_on_new_device)
}

#[tauri::command]
fn add_image(lab: State<Shared>, data: String, width: u16, height: u16) -> Result<Value, String> {
    let mut lab = lab.lock().map_err(|_| "storage".to_string())?;
    lab.add_image(&data, width, height)
}

#[tauri::command]
fn image(lab: State<Shared>, who: String, hash: String) -> Result<Option<String>, String> {
    let lab = lab.lock().map_err(|_| "storage".to_string())?;
    lab.image(&who, &hash)
}

#[tauri::command]
fn reset(lab: State<Shared>) -> Result<Value, String> {
    with(lab, Lab::reset)
}

/// A mesa salva; se não der para abrir, uma só na memória, sem tocar nos arquivos.
fn start(dir: std::path::PathBuf) -> Result<Lab, String> {
    Lab::open(dir).or_else(|error| {
        let mut lab = Lab::new()?;
        lab.warn(&format!(
            "a mesa salva não abriu ({error}); esta não será gravada"
        ));
        Ok(lab)
    })
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            app.manage(Mutex::new(start(app.path().app_data_dir()?)?));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            state, execute, save_note, set_online, backup, restore, reset, add_image, image
        ])
        .run(tauri::generate_context!())
        .expect("janela da bancada");
}
