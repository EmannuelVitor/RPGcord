//! Uma conexão da mesa sobre um canal: pedaços numerados. O canal não garante ordem nem entrega,
//! então um número que falta encerra a conexão e quem usa reconecta.

use std::{
    collections::VecDeque,
    io::{self, Read, Write},
    net::Shutdown,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, RecvTimeoutError},
        Arc, Mutex, MutexGuard, PoisonError,
    },
    time::{Duration, Instant},
};

use base64::{engine::general_purpose::STANDARD, Engine};
use cantinho_lan::conn::Conn;
use serde_json::{json, Value};

use super::socket::Bus;

/// Com o base64, cabe nos 256 KB que o Realtime aceita por mensagem.
pub const CHUNK: usize = 160 * 1024;

pub fn encode(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Outgoing {
    buffer: Vec<u8>,
    next: u64,
}

struct Incoming {
    messages: Receiver<Value>,
    buffer: VecDeque<u8>,
    expected: u64,
}

struct Shared {
    bus: Arc<dyn Bus>,
    topic: String,
    session: String,
    origin: String,
    closed: AtomicBool,
    timeout: Mutex<Option<Duration>>,
    outgoing: Mutex<Outgoing>,
    incoming: Mutex<Incoming>,
}

#[derive(Clone)]
pub struct RealtimeConn(Arc<Shared>);

impl RealtimeConn {
    pub fn new(
        bus: Arc<dyn Bus>,
        topic: String,
        session: String,
        origin: String,
        messages: Receiver<Value>,
    ) -> RealtimeConn {
        RealtimeConn(Arc::new(Shared {
            bus,
            topic,
            session,
            origin,
            closed: AtomicBool::new(false),
            timeout: Mutex::new(None),
            outgoing: Mutex::new(Outgoing {
                buffer: Vec::new(),
                next: 0,
            }),
            incoming: Mutex::new(Incoming {
                messages,
                buffer: VecDeque::new(),
                expected: 0,
            }),
        }))
    }

    /// Manda o que está acumulado; com `all`, também o último pedaço incompleto.
    fn drain(&self, out: &mut Outgoing, all: bool) -> io::Result<()> {
        while out.buffer.len() >= CHUNK || (all && !out.buffer.is_empty()) {
            let size = out.buffer.len().min(CHUNK);
            let piece: Vec<u8> = out.buffer.drain(..size).collect();
            let message = json!({ "s": self.0.session, "n": out.next, "d": encode(&piece) });
            out.next += 1;
            self.send(message)?;
        }
        Ok(())
    }

    fn send(&self, message: Value) -> io::Result<()> {
        let sent = self.0.bus.send(&self.0.topic, message);
        sent.map_err(|_| io::ErrorKind::BrokenPipe.into())
    }

    fn closed(&self) -> bool {
        self.0.closed.load(Ordering::SeqCst)
    }

    fn close(&self) {
        self.0.closed.store(true, Ordering::SeqCst);
    }
}

impl Read for RealtimeConn {
    fn read(&mut self, target: &mut [u8]) -> io::Result<usize> {
        let deadline = lock(&self.0.timeout).map(|limit| Instant::now() + limit);
        let mut inp = lock(&self.0.incoming);
        loop {
            if !inp.buffer.is_empty() {
                let n = target.len().min(inp.buffer.len());
                for (slot, byte) in target.iter_mut().zip(inp.buffer.drain(..n)) {
                    *slot = byte;
                }
                return Ok(n);
            }
            if self.closed() {
                return Ok(0);
            }
            if deadline.is_some_and(|at| Instant::now() >= at) {
                return Err(io::ErrorKind::TimedOut.into());
            }
            // em fatias, para um `shutdown` de outra thread ser visto
            let message = match inp.messages.recv_timeout(Duration::from_millis(50)) {
                Ok(message) => message,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => {
                    self.close();
                    continue;
                }
            };
            if message["s"].as_str() != Some(self.0.session.as_str()) {
                continue;
            }
            let Some(n) = message["n"].as_u64() else {
                continue;
            };
            if n < inp.expected {
                continue;
            }
            let data = message["d"].as_str().and_then(|d| STANDARD.decode(d).ok());
            match data {
                Some(bytes) if n == inp.expected => {
                    inp.expected += 1;
                    inp.buffer.extend(bytes);
                }
                // o fim, um número que falta ou um pedaço ilegível
                _ => self.close(),
            }
        }
    }
}

impl Write for RealtimeConn {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.closed() {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        let mut out = lock(&self.0.outgoing);
        out.buffer.extend(bytes);
        self.drain(&mut out, false)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.closed() {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        self.drain(&mut lock(&self.0.outgoing), true)
    }
}

impl Conn for RealtimeConn {
    fn read_timeout(&self, limit: Option<Duration>) -> io::Result<()> {
        *lock(&self.0.timeout) = limit;
        Ok(())
    }

    fn write_timeout(&self, _: Option<Duration>) -> io::Result<()> {
        // enviar só enfileira
        Ok(())
    }

    fn try_clone(&self) -> io::Result<Box<dyn Conn>> {
        Ok(Box::new(self.clone()))
    }

    fn shutdown(&self, how: Shutdown) {
        if self.closed() {
            return;
        }
        let mut out = lock(&self.0.outgoing);
        if how == Shutdown::Write {
            let _ = self.drain(&mut out, true);
        }
        let end = json!({ "s": self.0.session, "n": out.next, "end": true });
        out.next += 1;
        let _ = self.send(end);
        if how != Shutdown::Write {
            self.close();
        }
    }

    fn origin(&self) -> String {
        self.0.origin.clone()
    }
}
