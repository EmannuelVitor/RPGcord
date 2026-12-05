//! Janela da bancada de testes. Toda a lógica está em `cantinho-lab` e no núcleo.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{path::PathBuf, sync::Mutex};

use cantinho_lab::{
    net::{local_address, NetLab},
    Lab,
};
use serde_json::Value;
use tauri::{Manager, State};

/// O que a janela está mostrando.
enum Mode {
    Simulated(Box<Lab>),
    Network(Box<NetLab>),
}

struct Bench {
    dir: PathBuf,
    mode: Mode,
}

type Shared = Mutex<Bench>;

fn locked<T>(
    bench: State<Shared>,
    act: impl FnOnce(&mut Bench) -> Result<T, String>,
) -> Result<T, String> {
    let mut bench = bench.lock().map_err(|_| "storage".to_string())?;
    act(&mut bench)
}

impl Bench {
    fn state(&mut self) -> Value {
        match &mut self.mode {
            Mode::Simulated(lab) => lab.state(),
            Mode::Network(net) => net.state(),
        }
    }

    /// Para o que só existe na mesa simulada.
    fn simulated(&mut self) -> Result<&mut Lab, String> {
        match &mut self.mode {
            Mode::Simulated(lab) => Ok(lab),
            Mode::Network(_) => Err("forbidden".into()),
        }
    }

    fn network(&mut self) -> Result<&mut NetLab, String> {
        match &mut self.mode {
            Mode::Network(net) => Ok(net),
            Mode::Simulated(_) => Err("forbidden".into()),
        }
    }

    /// Fecha a ligação atual antes de abrir outra, para a porta ficar livre.
    fn switch(
        &mut self,
        open: impl FnOnce(&PathBuf) -> Result<NetLab, String>,
    ) -> Result<(), String> {
        self.mode = Mode::Simulated(Box::new(start(self.dir.clone())?));
        self.mode = Mode::Network(Box::new(open(&self.dir)?));
        Ok(())
    }
}

/// Roda uma ação e devolve o estado novo para a tela.
fn with(
    bench: State<Shared>,
    act: impl FnOnce(&mut Bench) -> Result<(), String>,
) -> Result<Value, String> {
    locked(bench, |bench| {
        act(bench)?;
        Ok(bench.state())
    })
}

#[tauri::command]
fn state(bench: State<Shared>) -> Result<Value, String> {
    with(bench, |_| Ok(()))
}

#[tauri::command]
fn execute(bench: State<Shared>, who: String, command: Value) -> Result<Value, String> {
    with(bench, |bench| match &mut bench.mode {
        Mode::Simulated(lab) => lab.execute(&who, command),
        Mode::Network(net) => net.execute(command),
    })
}

#[tauri::command(rename_all = "snake_case")]
fn save_note(
    bench: State<Shared>,
    who: String,
    content: String,
    with_gm: bool,
    people: Vec<String>,
) -> Result<Value, String> {
    with(bench, |bench| match &mut bench.mode {
        Mode::Simulated(lab) => lab.note(&who, &content, with_gm, &people),
        Mode::Network(net) => net.note(&content, with_gm, &people),
    })
}

#[tauri::command]
fn set_online(bench: State<Shared>, who: String, online: bool) -> Result<Value, String> {
    with(bench, |bench| bench.simulated()?.set_online(&who, online))
}

#[tauri::command]
fn backup(bench: State<Shared>) -> Result<Value, String> {
    with(bench, |bench| bench.simulated()?.backup())
}

#[tauri::command]
fn restore(bench: State<Shared>) -> Result<Value, String> {
    with(bench, |bench| bench.simulated()?.restore_on_new_device())
}

#[tauri::command]
fn reset(bench: State<Shared>) -> Result<Value, String> {
    with(bench, |bench| bench.simulated()?.reset())
}

#[tauri::command]
fn add_image(bench: State<Shared>, data: String, width: u16, height: u16) -> Result<Value, String> {
    locked(bench, |bench| match &mut bench.mode {
        Mode::Simulated(lab) => lab.add_image(&data, width, height),
        Mode::Network(net) => net.add_image(&data, width, height),
    })
}

#[tauri::command]
fn image(bench: State<Shared>, who: String, hash: String) -> Result<Option<String>, String> {
    locked(bench, |bench| match &mut bench.mode {
        Mode::Simulated(lab) => lab.image(&who, &hash),
        Mode::Network(net) => Ok(net.image(&hash)),
    })
}

#[tauri::command]
fn simulate(bench: State<Shared>) -> Result<Value, String> {
    with(bench, |bench| {
        bench.mode = Mode::Simulated(Box::new(start(bench.dir.clone())?));
        Ok(())
    })
}

#[tauri::command]
fn open_master(bench: State<Shared>, name: String) -> Result<Value, String> {
    with(bench, |bench| {
        bench.switch(|dir| NetLab::master(dir, &name, local_address()))
    })
}

#[tauri::command]
fn join(bench: State<Shared>, name: String, code: String) -> Result<Value, String> {
    with(bench, |bench| {
        bench.switch(|dir| NetLab::player(dir, &name, &code))
    })
}

#[tauri::command]
fn accept(bench: State<Shared>, id: String) -> Result<Value, String> {
    with(bench, |bench| bench.network()?.accept(&id))
}

#[tauri::command]
fn reject(bench: State<Shared>, id: String) -> Result<Value, String> {
    with(bench, |bench| bench.network()?.reject(&id))
}

/// A mesa salva; se não der para abrir, uma só na memória, sem tocar nos arquivos.
fn start(dir: PathBuf) -> Result<Lab, String> {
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
            let dir = app.path().app_data_dir()?;
            let mode = Mode::Simulated(Box::new(start(dir.clone())?));
            app.manage(Mutex::new(Bench { dir, mode }));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            state,
            execute,
            save_note,
            set_online,
            backup,
            restore,
            reset,
            add_image,
            image,
            simulate,
            open_master,
            join,
            accept,
            reject
        ])
        .run(tauri::generate_context!())
        .expect("janela da bancada");
}
