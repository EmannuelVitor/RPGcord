//! A ponta de saída de uma conexão: uma thread escreve, e quem manda nunca espera a rede.

use std::{
    net::{Shutdown, TcpStream},
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc::{sync_channel, RecvTimeoutError, SyncSender},
        Arc,
    },
    thread,
};

use crate::{channel::Sender, frame::Frame, LanError, Limits};

/// Quadros que cabem na fila antes de desistir de um par lento.
const QUEUE: usize = 1024;

pub(crate) struct Link {
    frames: SyncSender<Frame>,
    socket: TcpStream,
    /// Bytes que ainda não saíram.
    pub queued: Arc<AtomicUsize>,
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
        let queued = Arc::new(AtomicUsize::new(0));
        let pending = queued.clone();
        thread::spawn(move || {
            loop {
                let frame = match queue.recv_timeout(heartbeat) {
                    Ok(frame) => frame,
                    Err(RecvTimeoutError::Timeout) => Frame::Ping,
                    Err(RecvTimeoutError::Disconnected) => break,
                };
                if sender.send(&frame).is_err() {
                    let _ = closing.shutdown(Shutdown::Both);
                    drop(queue);
                    pending.store(0, Ordering::SeqCst);
                    return;
                }
                pending.fetch_sub(size(&frame), Ordering::SeqCst);
            }
            // fechar só a escrita deixa o outro lado ler o que foi enviado
            let _ = closing.shutdown(Shutdown::Write);
        });
        Ok(Link {
            frames,
            socket,
            queued,
            serial,
        })
    }

    pub fn send(&self, frame: Frame) {
        let bytes = size(&frame);
        self.queued.fetch_add(bytes, Ordering::SeqCst);
        if self.frames.try_send(frame).is_err() {
            self.queued.fetch_sub(bytes, Ordering::SeqCst);
            self.cut();
        }
    }

    /// Encerra já, sem esperar a fila.
    pub fn cut(&self) {
        let _ = self.socket.shutdown(Shutdown::Both);
    }
}

/// Só as mensagens do motor pesam; o resto é de poucos bytes.
fn size(frame: &Frame) -> usize {
    match frame {
        Frame::Engine(bytes) => bytes.len(),
        _ => 0,
    }
}
