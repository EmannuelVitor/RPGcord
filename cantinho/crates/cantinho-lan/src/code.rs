//! O código de entrada: onde está o mestre e como reconhecê-lo. Não é segredo.

use std::net::{Ipv4Addr, SocketAddrV4};

use crate::LanError;

/// Base32 de Crockford: sem I, L, O e U.
const SYMBOLS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const LENGTH: usize = 26;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Code {
    pub addr: SocketAddrV4,
    /// Impressão da chave do mestre.
    pub master: [u8; 10],
}

impl Code {
    pub fn encode(&self) -> String {
        let mut bytes = [0; 16];
        bytes[..4].copy_from_slice(&self.addr.ip().octets());
        bytes[4..6].copy_from_slice(&self.addr.port().to_be_bytes());
        bytes[6..].copy_from_slice(&self.master);
        let value = u128::from_be_bytes(bytes);
        // 25 símbolos levam 125 bits; o último leva os 3 restantes e dois zeros
        let mut text = String::new();
        for i in 0..LENGTH {
            let index = if i < LENGTH - 1 {
                (value >> (123 - 5 * i)) & 31
            } else {
                (value & 7) << 2
            };
            if matches!(i, 5 | 10 | 15 | 20) {
                text.push('-');
            }
            text.push(char::from(SYMBOLS[index as usize]));
        }
        text
    }

    pub fn parse(text: &str) -> Result<Code, LanError> {
        let mut values = Vec::with_capacity(LENGTH);
        for c in text.chars().filter(|c| !c.is_whitespace() && *c != '-') {
            let c = match c.to_ascii_uppercase() {
                'O' => '0',
                'I' | 'L' => '1',
                other => other,
            };
            let value = SYMBOLS
                .iter()
                .position(|&s| char::from(s) == c)
                .ok_or(LanError::Invalid)?;
            if values.len() == LENGTH {
                return Err(LanError::Invalid);
            }
            values.push(value as u128);
        }
        let (&last, rest) = values.split_last().ok_or(LanError::Invalid)?;
        if values.len() != LENGTH || last & 3 != 0 {
            return Err(LanError::Invalid);
        }
        let high = rest.iter().fold(0u128, |value, &s| (value << 5) | s);
        let bytes = ((high << 3) | (last >> 2)).to_be_bytes();
        let mut master = [0; 10];
        master.copy_from_slice(&bytes[6..]);
        let ip = Ipv4Addr::new(bytes[0], bytes[1], bytes[2], bytes[3]);
        Ok(Code {
            addr: SocketAddrV4::new(ip, u16::from_be_bytes([bytes[4], bytes[5]])),
            master,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Code {
        Code {
            addr: SocketAddrV4::new(Ipv4Addr::new(192, 168, 0, 17), 47_123),
            master: [0, 1, 2, 250, 251, 252, 7, 8, 9, 255],
        }
    }

    #[test]
    fn code_roundtrip_with_dashes_lowercase_and_lookalikes() {
        let text = sample().encode();
        assert_eq!(text.len(), 30);
        assert_eq!(
            text.split('-').map(str::len).collect::<Vec<_>>(),
            [5, 5, 5, 5, 6]
        );
        assert_eq!(Code::parse(&text), Ok(sample()));
        let typed = format!(
            "  {}  ",
            text.to_lowercase()
                .replace('-', " ")
                .replace('0', "o")
                .replace('1', "l")
        );
        assert_eq!(Code::parse(&typed), Ok(sample()));
    }

    #[test]
    fn bad_codes_are_invalid() {
        let good = sample().encode().replace('-', "");
        let short = &good[..25];
        let long = format!("{good}0");
        let with_u = format!("U{}", &good[1..]);
        let accented = format!("é{}", &good[1..]);
        let dirty_tail = format!("{}1", &good[..25]);
        for text in ["", short, &long, &with_u, &accented, &dirty_tail] {
            assert_eq!(Code::parse(text), Err(LanError::Invalid), "{text}");
        }
    }
}
