//! Os links `app.cantinho://` que o Windows entrega. Quem decide se são um convite é a tela.

use std::sync::Mutex;

use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_deep_link::DeepLinkExt;

/// O último link recebido, até a tela buscar.
#[derive(Default)]
pub struct Pending(Mutex<Option<String>>);

pub fn listen(window: &AppHandle) {
    window.manage(Pending::default());
    // só a versão final se registra: o executável de desenvolvimento muda de lugar
    #[cfg(not(debug_assertions))]
    let _ = window.deep_link().register_all();
    let keep = {
        let window = window.clone();
        move |urls: Vec<tauri::Url>| {
            if let (Some(url), Ok(mut pending)) = (urls.first(), window.state::<Pending>().0.lock())
            {
                *pending = Some(url.to_string());
            }
            let _ = window.emit("link", ());
        }
    };
    if let Ok(Some(urls)) = window.deep_link().get_current() {
        keep(urls);
    }
    window
        .deep_link()
        .on_open_url(move |event| keep(event.urls()));
}

#[tauri::command]
pub fn take_link(pending: State<Pending>) -> Option<String> {
    pending.0.lock().ok()?.take()
}
