//! A ponta de saída de uma conexão: uma thread escreve, e quem manda nunca espera a rede.

use std::{
    net::{Shutdown, TcpStream},
    sync::mpsc::{sync_channel, RecvTimeoutError, SyncSender},
    thread,
};

use crate::{channel::Sender, frame::Frame, LanError, Limits};

/// Quadros que cabem na fila antes de desistir de um par lento.
const QUEUE: usize = 1024;

pub(crate) struct Link {
    frames: SyncSender<Frame>,
    socket: TcpStream,
    /// Distingue esta conexão de outra da mesma pessoa.
    pub serial: u64,
}

impl Link {
    /// Soltar o `Link` envia o que está na fila e então encerra a escrita.
    pub fn start(mut sender: Sender, serial: u64, limits: &Limits) -> Result<Link, LanError> {
        let socket = sender.socket()?;
        socket
            .set_write_timeout(Some(limits.silence))
            .map_err(|_| LanError::Io)?;
        let closing = sender.socket()?;
        let (frames, queue) = sync_channel::<Frame>(QUEUE);
        let heartbeat = limits.heartbeat;
        thread::spawn(move || {
            loop {
                let frame = match queue.recv_timeout(heartbeat) {
                    Ok(frame) => frame,
                    Err(RecvTimeoutError::Timeout) => Frame::Ping,
                    Err(RecvTimeoutError::Disconnected) => break,
                };
                if sender.send(&frame).is_err() {
                    let _ = closing.shutdown(Shutdown::Both);
                    return;
                }
            }
            // fechar só a escrita deixa o outro lado ler o que foi enviado
            let _ = closing.shutdown(Shutdown::Write);
        });
        Ok(Link {
            frames,
            socket,
            serial,
        })
    }

    pub fn send(&self, frame: Frame) {
        if self.frames.try_send(frame).is_err() {
            self.cut();
        }
    }

    /// Encerra já, sem esperar a fila.
    pub fn cut(&self) {
        let _ = self.socket.shutdown(Shutdown::Both);
    }
}
