//! Pastas temporárias e atalhos dos testes.
#![allow(dead_code)]

use std::{
    path::PathBuf,
    sync::atomic::{AtomicU32, Ordering},
};

use cantinho_app::{App, AppState};
use cantinho_core::id::Id;
use cantinho_lan::silent;

pub struct Dir(pub PathBuf);

impl Dir {
    pub fn new() -> Dir {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("cantinho-app-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        Dir(path)
    }

    pub fn open(&self) -> App {
        App::open(self.0.clone(), silent()).unwrap()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn state(app: &mut App, selected: Option<Id>) -> AppState {
    app.state(selected).unwrap()
}

/// Um aparelho que já tem nome.
pub fn named(dir: &Dir, name: &str) -> App {
    let mut app = dir.open();
    app.set_name(name).unwrap();
    app
}

/// O menor arquivo que passa por WebP.
pub const WEBP: &[u8] = b"RIFF\0\0\0\0WEBPmapa";
