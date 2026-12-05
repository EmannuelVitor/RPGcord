//! Identificadores de entidades e de pessoas.

use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{de::Error, Deserialize, Deserializer, Serialize, Serializer};

use crate::env::Entropy;

/// ID de 16 bytes, escrito como 32 hexadecimais minúsculos.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id([u8; 16]);

impl Id {
    pub fn parse(s: &str) -> Option<Id> {
        let bytes = s.as_bytes();
        if bytes.len() != 32 {
            return None;
        }
        let digit = |c: u8| match c {
            b'0'..=b'9' => Some(c - b'0'),
            b'a'..=b'f' => Some(c - b'a' + 10),
            _ => None,
        };
        let mut out = [0; 16];
        for (slot, pair) in out.iter_mut().zip(bytes.as_chunks::<2>().0) {
            *slot = digit(pair[0])? * 16 + digit(pair[1])?;
        }
        Some(Id(out))
    }

    pub(crate) fn from_u128(value: u128) -> Id {
        Id(value.to_be_bytes())
    }

    pub fn random(entropy: &mut dyn Entropy) -> Id {
        let mut out = [0; 16];
        entropy.fill(&mut out);
        Id(out)
    }
}

impl std::fmt::Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

/// Chave pública Ed25519 (32 bytes), escrita em base64.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerId([u8; 32]);

impl PlayerId {
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    pub fn from_bytes(bytes: [u8; 32]) -> PlayerId {
        PlayerId(bytes)
    }

    pub fn parse(s: &str) -> Option<PlayerId> {
        if s.len() != 44 {
            return None;
        }
        STANDARD.decode(s).ok()?.try_into().ok().map(PlayerId)
    }
}

impl std::fmt::Display for PlayerId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&STANDARD.encode(self.0))
    }
}

macro_rules! text_serde {
    ($name:ident) => {
        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}({self})", stringify!($name))
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.collect_str(self)
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                let text = String::deserialize(d)?;
                $name::parse(&text).ok_or_else(|| D::Error::custom("identificador inválido"))
            }
        }
    };
}

text_serde!(Id);
text_serde!(PlayerId);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_roundtrip() {
        let s = "000102030405060708090a0b0c0d0e0f";
        assert_eq!(
            serde_json::to_string(&Id::parse(s).unwrap()).unwrap(),
            format!("\"{s}\"")
        );
    }

    #[test]
    fn id_rejects_bad_input() {
        for s in [
            "",
            "xyz",
            "00",
            "000102030405060708090A0B0C0D0E0F",
            "é00102030405060708090a0b0c0d0e0",
        ] {
            assert!(Id::parse(s).is_none(), "{s}");
        }
    }

    #[test]
    fn id_deserialize_rejects_bad_input() {
        assert!(serde_json::from_str::<Id>("\"zz\"").is_err());
    }

    #[test]
    fn player_id_needs_32_bytes() {
        let p = PlayerId::from_bytes([7; 32]);
        let s = serde_json::to_string(&p).unwrap();
        assert_eq!(s.len(), 46);
        assert_eq!(PlayerId::parse(s.trim_matches('"')), Some(p));
        assert!(PlayerId::parse("AAAA").is_none());
    }
}
