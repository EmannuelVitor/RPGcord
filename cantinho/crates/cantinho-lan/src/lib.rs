//! O jogo pela rede local: canal cifrado e autenticado sobre o `Host`.
#![forbid(unsafe_code)]

pub mod channel;
#[cfg(test)]
mod channel_tests;
pub mod code;
pub mod conn;
pub mod frame;
pub mod identity;
mod link;
mod master;
mod player;

use std::{
    net::{IpAddr, Ipv4Addr, UdpSocket},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use cantinho_host::Host;
use serde::Serialize;

pub use master::{Door, Entry, Master, Waiting};
pub use player::{Player, Status};

/// O `Host` que a rede e a tela dividem.
pub type Shared<S, C, E> = Arc<Mutex<Host<S, C, E>>>;

/// Sorteio que pode trocar de thread.
pub trait Entropy: cantinho_core::env::Entropy + Send {}
impl<T: cantinho_core::env::Entropy + Send> Entropy for T {}

/// O maior quadro de quem ainda não foi aceito.
const WAITING_FRAME: usize = 4096;

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub handshake: Duration,
    /// Quanto alguém pode ficar aguardando a aceitação.
    pub waiting: Duration,
    pub heartbeat: Duration,
    pub silence: Duration,
    /// Primeira espera antes de reconectar; dobra até `retry_max`.
    pub retry: Duration,
    pub retry_max: Duration,
    pub connections: usize,
    /// Quantas conexões de um mesmo endereço podem estar chegando ou aguardando.
    pub per_address: usize,
    /// Bytes na fila de saída de um membro a partir dos quais o mestre para de atendê-lo.
    pub backlog: usize,
    pub queue: usize,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            handshake: Duration::from_secs(10),
            waiting: Duration::from_secs(300),
            heartbeat: Duration::from_secs(15),
            silence: Duration::from_secs(45),
            retry: Duration::from_secs(1),
            retry_max: Duration::from_secs(30),
            connections: 32,
            per_address: 4,
            backlog: crate::frame::MAX_FRAME,
            queue: 8,
        }
    }
}

/// Endereço privado, de enlace ou do próprio aparelho.
pub fn is_local(ip: Ipv4Addr) -> bool {
    ip.is_loopback() || ip.is_private() || ip.is_link_local()
}

/// Uma thread que morreu com a trava não pode parar as outras.
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// O endereço deste PC na rede local, sem enviar nada; sem rede, só ele mesmo.
pub fn local_address() -> Ipv4Addr {
    let found = UdpSocket::bind("0.0.0.0:0").and_then(|socket| {
        socket.connect("10.254.254.254:9")?;
        socket.local_addr()
    });
    match found.map(|address| address.ip()) {
        Ok(IpAddr::V4(ip)) if is_local(ip) => ip,
        _ => Ipv4Addr::LOCALHOST,
    }
}

/// Chamado quando algo muda na mesa, para a tela buscar o estado. Nunca com uma trava na mão.
pub type Notify = Arc<dyn Fn() + Send + Sync>;

/// Para quem não precisa de aviso.
pub fn silent() -> Notify {
    Arc::new(|| {})
}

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
