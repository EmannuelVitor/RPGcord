//! O que a mesa precisa de uma conexão, seja TCP ou outra coisa.

use std::{
    io::{self, ErrorKind, Read, Write},
    net::{IpAddr, Shutdown, SocketAddr, SocketAddrV4, TcpListener, TcpStream},
    thread,
    time::Duration,
};

use crate::{is_local, LanError};

pub trait Conn: Read + Write + Send {
    fn read_timeout(&self, limit: Option<Duration>) -> io::Result<()>;
    fn write_timeout(&self, limit: Option<Duration>) -> io::Result<()>;
    fn try_clone(&self) -> io::Result<Box<dyn Conn>>;
    fn shutdown(&self, how: Shutdown);
    /// De onde vem, para limitar quantos batem à porta do mesmo lugar.
    fn origin(&self) -> String;
}

/// Por onde o mestre recebe conexões.
pub trait Accept: Send {
    /// A próxima conexão, ou `None` se nenhuma chegou em `wait`.
    fn accept(&mut self, wait: Duration) -> Option<Box<dyn Conn>>;
}

/// Por onde o jogador chega ao mestre.
pub trait Dial: Send + Sync {
    fn dial(&self, timeout: Duration) -> Result<Box<dyn Conn>, LanError>;
}

impl Conn for TcpStream {
    fn read_timeout(&self, limit: Option<Duration>) -> io::Result<()> {
        self.set_read_timeout(limit)
    }

    fn write_timeout(&self, limit: Option<Duration>) -> io::Result<()> {
        self.set_write_timeout(limit)
    }

    fn try_clone(&self) -> io::Result<Box<dyn Conn>> {
        Ok(Box::new(TcpStream::try_clone(self)?))
    }

    fn shutdown(&self, how: Shutdown) {
        let _ = TcpStream::shutdown(self, how);
    }

    fn origin(&self) -> String {
        self.peer_addr()
            .map(|address| address.ip().to_string())
            .unwrap_or_default()
    }
}

/// Aceita só quem está na rede local.
pub(crate) struct Tcp(TcpListener);

impl Tcp {
    pub fn bind(address: SocketAddrV4) -> Result<(Tcp, u16), LanError> {
        let listener = TcpListener::bind(address).map_err(|error| bind_error(error.kind()))?;
        listener.set_nonblocking(true).map_err(|_| LanError::Io)?;
        let port = listener.local_addr().map_err(|_| LanError::Io)?.port();
        Ok((Tcp(listener), port))
    }
}

impl Accept for Tcp {
    fn accept(&mut self, wait: Duration) -> Option<Box<dyn Conn>> {
        let Ok((stream, from)) = self.0.accept() else {
            thread::sleep(wait);
            return None;
        };
        let local = matches!(from.ip(), IpAddr::V4(ip) if is_local(ip));
        (local && stream.set_nonblocking(false).is_ok() && stream.set_nodelay(true).is_ok())
            .then(|| Box::new(stream) as Box<dyn Conn>)
    }
}

impl Dial for SocketAddrV4 {
    fn dial(&self, timeout: Duration) -> Result<Box<dyn Conn>, LanError> {
        let stream = TcpStream::connect_timeout(&SocketAddr::V4(*self), timeout)
            .map_err(|_| LanError::Io)?;
        stream.set_nodelay(true).map_err(|_| LanError::Io)?;
        Ok(Box::new(stream))
    }
}

fn bind_error(kind: ErrorKind) -> LanError {
    match kind {
        // no Windows, uma porta de uma faixa reservada dá "sem permissão"
        ErrorKind::AddrInUse | ErrorKind::PermissionDenied => LanError::Busy,
        _ => LanError::Io,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_port_the_system_refuses_counts_as_busy() {
        assert_eq!(bind_error(ErrorKind::AddrInUse), LanError::Busy);
        // no Windows, uma porta de uma faixa reservada
        assert_eq!(bind_error(ErrorKind::PermissionDenied), LanError::Busy);
        assert_eq!(bind_error(ErrorKind::AddrNotAvailable), LanError::Io);
    }
}
