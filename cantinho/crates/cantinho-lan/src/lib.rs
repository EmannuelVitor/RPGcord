//! O jogo pela rede local: canal cifrado e autenticado sobre o `Host`.
#![forbid(unsafe_code)]

pub mod channel;
#[cfg(test)]
mod channel_tests;
pub mod code;
pub mod frame;
pub mod identity;

use serde::Serialize;

/// Códigos estáveis, como os do motor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LanError {
    Invalid,
    Io,
    /// A porta guardada está ocupada.
    Busy,
    Handshake,
    WrongMaster,
    Rejected,
    Protocol,
    Storage,
}

#[cfg(test)]
mod testing {
    use std::{
        path::PathBuf,
        sync::atomic::{AtomicU32, Ordering},
    };

    /// Pasta temporária apagada ao fim do teste.
    pub struct Dir(pub PathBuf);

    impl Dir {
        pub fn new() -> Dir {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("cantinho-lan-{}-{n}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            Dir(path)
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}
