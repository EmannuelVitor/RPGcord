//! Canal Noise XX sobre TCP, preso à identidade de cada lado.

use std::{
    io::{Read, Write},
    net::{Shutdown, TcpStream},
    sync::Arc,
    time::{Duration, Instant},
};

use cantinho_core::{id::PlayerId, text::clean_line};
use snow::{Builder, HandshakeState, StatelessTransportState};

use crate::{
    frame::{Frame, MAX_FRAME},
    identity::{fingerprint, verify, Identity},
    LanError,
};

const PATTERN: &str = "Noise_XX_25519_ChaChaPoly_SHA256";
const LABEL: &[u8] = b"cantinho/lan/v1";
/// Maior registro do Noise e o que cabe nele depois da autenticação.
const RECORD: usize = 65_535;
const CHUNK: usize = RECORD - 16;
/// Chave, assinatura e um nome curto.
const HELLO_LIMIT: usize = 32 + 64 + 320;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Peer {
    pub id: PlayerId,
    pub name: String,
}

/// A apresentação de quem assina a própria chave de canal.
pub(crate) fn hello(me: &Identity, name: &str, channel_key: &[u8]) -> Vec<u8> {
    let signature = me.sign(&[LABEL, channel_key].concat());
    let name = clean_line(name, 80);
    [me.id().as_bytes().as_slice(), &signature, name.as_bytes()].concat()
}

fn read_hello(bytes: &[u8], channel_key: Option<&[u8]>) -> Result<Peer, LanError> {
    let channel_key = channel_key.ok_or(LanError::Handshake)?;
    let (id, rest) = bytes.split_first_chunk::<32>().ok_or(LanError::Handshake)?;
    let (signature, name) = rest.split_first_chunk::<64>().ok_or(LanError::Handshake)?;
    let id = PlayerId::from_bytes(*id);
    if !verify(id, &[LABEL, channel_key].concat(), signature) {
        return Err(LanError::Handshake);
    }
    let name = clean_line(&String::from_utf8_lossy(name), 80);
    Ok(Peer {
        id,
        name: if name.is_empty() {
            "Sem nome".into()
        } else {
            name
        },
    })
}

/// Lê tudo antes do prazo; pingar um byte de cada vez não o adia.
fn read_by(stream: &mut TcpStream, buffer: &mut [u8], deadline: Instant) -> Result<(), LanError> {
    let mut filled = 0;
    while filled < buffer.len() {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(LanError::Handshake);
        }
        stream
            .set_read_timeout(Some(left))
            .map_err(|_| LanError::Io)?;
        match stream.read(&mut buffer[filled..]) {
            Ok(0) | Err(_) => return Err(LanError::Handshake),
            Ok(n) => filled += n,
        }
    }
    Ok(())
}

fn write_record(stream: &mut TcpStream, record: &[u8]) -> Result<(), LanError> {
    let length = u16::try_from(record.len()).map_err(|_| LanError::Protocol)?;
    let bytes = [&length.to_be_bytes(), record].concat();
    stream.write_all(&bytes).map_err(|_| LanError::Io)
}

struct Handshake {
    stream: TcpStream,
    state: HandshakeState,
    channel_key: Vec<u8>,
    deadline: Instant,
}

impl Handshake {
    fn start(stream: TcpStream, initiator: bool, timeout: Duration) -> Result<Handshake, LanError> {
        let fail = |_| LanError::Handshake;
        let params: snow::params::NoiseParams = PATTERN.parse().map_err(fail)?;
        let keys = Builder::new(params.clone())
            .generate_keypair()
            .map_err(fail)?;
        let builder = Builder::new(params)
            .local_private_key(&keys.private)
            .map_err(fail)?;
        let state = if initiator {
            builder.build_initiator()
        } else {
            builder.build_responder()
        }
        .map_err(fail)?;
        stream.set_nodelay(true).map_err(|_| LanError::Io)?;
        stream
            .set_write_timeout(Some(timeout))
            .map_err(|_| LanError::Io)?;
        Ok(Handshake {
            stream,
            state,
            channel_key: keys.public,
            deadline: Instant::now() + timeout,
        })
    }

    fn send(&mut self, payload: &[u8]) -> Result<(), LanError> {
        let mut record = vec![0; 1024];
        let n = self
            .state
            .write_message(payload, &mut record)
            .map_err(|_| LanError::Handshake)?;
        write_record(&mut self.stream, &record[..n])
    }

    fn receive(&mut self) -> Result<Vec<u8>, LanError> {
        let mut length = [0; 2];
        read_by(&mut self.stream, &mut length, self.deadline)?;
        let length = usize::from(u16::from_be_bytes(length));
        if length > HELLO_LIMIT + 128 {
            return Err(LanError::Handshake);
        }
        let mut record = vec![0; length];
        read_by(&mut self.stream, &mut record, self.deadline)?;
        let mut payload = vec![0; length];
        let n = self
            .state
            .read_message(&record, &mut payload)
            .map_err(|_| LanError::Handshake)?;
        payload.truncate(n);
        Ok(payload)
    }

    fn finish(self) -> Result<(Sender, Receiver), LanError> {
        let state = Arc::new(
            self.state
                .into_stateless_transport_mode()
                .map_err(|_| LanError::Handshake)?,
        );
        self.stream
            .set_read_timeout(None)
            .and_then(|()| self.stream.set_write_timeout(None))
            .map_err(|_| LanError::Io)?;
        let reading = self.stream.try_clone().map_err(|_| LanError::Io)?;
        let sender = Sender {
            stream: self.stream,
            state: state.clone(),
            nonce: 0,
        };
        let receiver = Receiver {
            stream: reading,
            state,
            nonce: 0,
        };
        Ok((sender, receiver))
    }
}

/// Lado do mestre: apresenta-se primeiro e só então sabe quem é o outro.
pub fn accept(
    stream: TcpStream,
    me: &Identity,
    my_name: &str,
    timeout: Duration,
) -> Result<(Sender, Receiver, Peer), LanError> {
    let mut handshake = Handshake::start(stream, false, timeout)?;
    handshake.receive()?;
    let mine = hello(me, my_name, &handshake.channel_key);
    handshake.send(&mine)?;
    let theirs = handshake.receive()?;
    let peer = read_hello(&theirs, handshake.state.get_remote_static())?;
    let (sender, receiver) = handshake.finish()?;
    Ok((sender, receiver, peer))
}

/// Lado do jogador: desiste, sem se revelar, se o mestre não for o do código.
pub fn connect(
    stream: TcpStream,
    me: &Identity,
    my_name: &str,
    expected: [u8; 10],
    timeout: Duration,
) -> Result<(Sender, Receiver, Peer), LanError> {
    connect_with(stream, expected, |key| hello(me, my_name, key), timeout)
}

pub(crate) fn connect_with(
    stream: TcpStream,
    expected: [u8; 10],
    introduce: impl Fn(&[u8]) -> Vec<u8>,
    timeout: Duration,
) -> Result<(Sender, Receiver, Peer), LanError> {
    let mut handshake = Handshake::start(stream, true, timeout)?;
    handshake.send(&[])?;
    let theirs = handshake.receive()?;
    let master = read_hello(&theirs, handshake.state.get_remote_static())?;
    if fingerprint(master.id) != expected {
        let _ = handshake.stream.shutdown(Shutdown::Both);
        return Err(LanError::WrongMaster);
    }
    let mine = introduce(&handshake.channel_key);
    handshake.send(&mine)?;
    let (sender, receiver) = handshake.finish()?;
    Ok((sender, receiver, master))
}

pub struct Sender {
    stream: TcpStream,
    state: Arc<StatelessTransportState>,
    nonce: u64,
}

impl Sender {
    /// O quadro vai em registros; o primeiro começa com o tamanho total.
    pub fn send(&mut self, frame: &Frame) -> Result<(), LanError> {
        let body = frame.encode();
        if body.len() > MAX_FRAME {
            return Err(LanError::Protocol);
        }
        let length = (body.len() as u32).to_be_bytes();
        let bytes = [&length, body.as_slice()].concat();
        let mut record = vec![0; RECORD];
        for chunk in bytes.chunks(CHUNK) {
            let n = self
                .state
                .write_message(self.nonce, chunk, &mut record)
                .map_err(|_| LanError::Protocol)?;
            self.nonce += 1;
            write_record(&mut self.stream, &record[..n])?;
        }
        Ok(())
    }

    pub fn socket(&self) -> Result<TcpStream, LanError> {
        self.stream.try_clone().map_err(|_| LanError::Io)
    }
}

pub struct Receiver {
    stream: TcpStream,
    state: Arc<StatelessTransportState>,
    nonce: u64,
}

impl Receiver {
    /// Silêncio maior que isto encerra a leitura.
    pub fn silence(&self, limit: Duration) -> Result<(), LanError> {
        self.stream
            .set_read_timeout(Some(limit))
            .map_err(|_| LanError::Io)
    }

    fn record(&mut self) -> Result<Vec<u8>, LanError> {
        let mut length = [0; 2];
        self.stream
            .read_exact(&mut length)
            .map_err(|_| LanError::Io)?;
        let mut record = vec![0; usize::from(u16::from_be_bytes(length))];
        self.stream
            .read_exact(&mut record)
            .map_err(|_| LanError::Io)?;
        let mut plain = vec![0; record.len()];
        let n = self
            .state
            .read_message(self.nonce, &record, &mut plain)
            .map_err(|_| LanError::Protocol)?;
        self.nonce += 1;
        plain.truncate(n);
        Ok(plain)
    }

    /// `limit` é consultado quando o quadro chega, pois quem aguarda pode ter sido aceito.
    pub fn receive(&mut self, limit: impl Fn() -> usize) -> Result<Frame, LanError> {
        let first = self.record()?;
        let (length, rest) = first.split_first_chunk::<4>().ok_or(LanError::Protocol)?;
        let length = u32::from_be_bytes(*length) as usize;
        if length > limit().min(MAX_FRAME) || rest.len() > length {
            return Err(LanError::Protocol);
        }
        let mut body = rest.to_vec();
        while body.len() < length {
            let more = self.record()?;
            if more.is_empty() || body.len() + more.len() > length {
                return Err(LanError::Protocol);
            }
            body.extend(more);
        }
        Frame::decode(&body)
    }
}
