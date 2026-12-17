//! O que atravessa o canal.

use cantinho_core::{id::Id, protocol::MAX_MESSAGE_BYTES};

use crate::LanError;

/// Um byte de tipo mais a maior mensagem do motor.
pub const MAX_FRAME: usize = MAX_MESSAGE_BYTES + 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Frame {
    /// O mestre ainda não aceitou.
    Waiting,
    Welcome {
        campaign: Id,
    },
    Rejected,
    /// A mesma pessoa passou a jogar por outro aparelho.
    Elsewhere,
    Ping,
    /// Mensagem do motor, repassada sem olhar.
    Engine(Vec<u8>),
}

impl Frame {
    pub fn encode(&self) -> Vec<u8> {
        match self {
            Frame::Waiting => vec![1],
            Frame::Welcome { campaign } => [&[2], campaign.to_string().as_bytes()].concat(),
            Frame::Rejected => vec![3],
            Frame::Ping => vec![4],
            Frame::Elsewhere => vec![6],
            Frame::Engine(bytes) => [&[5], bytes.as_slice()].concat(),
        }
    }

    pub fn decode(bytes: &[u8]) -> Result<Frame, LanError> {
        let (&kind, body) = bytes.split_first().ok_or(LanError::Protocol)?;
        match (kind, body) {
            (1, []) => Ok(Frame::Waiting),
            (2, id) => std::str::from_utf8(id)
                .ok()
                .and_then(Id::parse)
                .map(|campaign| Frame::Welcome { campaign })
                .ok_or(LanError::Protocol),
            (3, []) => Ok(Frame::Rejected),
            (4, []) => Ok(Frame::Ping),
            (6, []) => Ok(Frame::Elsewhere),
            (5, body) => Ok(Frame::Engine(body.to_vec())),
            _ => Err(LanError::Protocol),
        }
    }
}
