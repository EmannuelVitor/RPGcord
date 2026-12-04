//! Mensagens entre os aparelhos e o formato do que é gravado.

use serde::{de::DeserializeOwned, Deserialize, Serialize};

use crate::{
    command::Command,
    error::ErrorCode,
    id::{Id, PlayerId},
    view::{Delta, View},
};

pub const PROTOCOL_VERSION: u8 = 1;
pub const MAX_MESSAGE_BYTES: usize = 16 * 1024 * 1024;
const STORED_FORMAT: u8 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Envelope {
    pub v: u8,
    pub campaign: Id,
    pub body: Body,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Body {
    Hello {
        revision: u64,
    },
    Command {
        id: Id,
        command: Command,
    },
    View {
        view: View,
    },
    Delta {
        delta: Delta,
    },
    Ack {
        id: Id,
        error: Option<ErrorCode>,
    },
    Removed {
        revision: u64,
    },
    /// As imagens são tratadas por quem guarda arquivos, fora da autoridade e da réplica.
    WantImage {
        hash: String,
    },
    Image {
        hash: String,
        #[serde(with = "base64_bytes")]
        data: Vec<u8>,
    },
}

mod base64_bytes {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use serde::{de::Error, Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(bytes: &[u8], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&STANDARD.encode(bytes))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        STANDARD
            .decode(String::deserialize(d)?)
            .map_err(D::Error::custom)
    }
}

impl Envelope {
    pub fn new(campaign: Id, body: Body) -> Envelope {
        Envelope {
            v: PROTOCOL_VERSION,
            campaign,
            body,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Outbound {
    pub to: PlayerId,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    Changed {
        campaign: Id,
    },
    CommandDone {
        campaign: Id,
        id: Id,
        error: Option<ErrorCode>,
    },
    Removed {
        campaign: Id,
    },
}

/// Resultado de uma entrada: o próximo estado e o que fazer depois de gravá-lo.
#[derive(Debug)]
pub struct Transition<T> {
    pub next: T,
    pub outbound: Vec<Outbound>,
    pub events: Vec<Event>,
}

impl<T> Transition<T> {
    pub(crate) fn quiet(next: T) -> Transition<T> {
        Transition {
            next,
            outbound: Vec::new(),
            events: Vec::new(),
        }
    }
}

/// Serializar estes tipos não falha: as chaves dos mapas são sempre texto.
pub fn encode(envelope: &Envelope) -> Vec<u8> {
    serde_json::to_vec(envelope).expect("mensagem serializável")
}

/// Bytes de fora. O limite de aninhamento é o padrão do `serde_json`.
pub fn decode(bytes: &[u8]) -> Result<Envelope, ErrorCode> {
    if bytes.len() > MAX_MESSAGE_BYTES {
        return Err(ErrorCode::Protocol);
    }
    let envelope: Envelope = serde_json::from_slice(bytes).map_err(|_| ErrorCode::Protocol)?;
    if envelope.v != PROTOCOL_VERSION {
        return Err(ErrorCode::Protocol);
    }
    Ok(envelope)
}

#[derive(Serialize, Deserialize)]
struct Stored<T> {
    format: u8,
    kind: String,
    data: T,
}

pub(crate) fn save<T: Serialize>(kind: &str, data: &T) -> Vec<u8> {
    let stored = Stored {
        format: STORED_FORMAT,
        kind: kind.to_string(),
        data,
    };
    serde_json::to_vec(&stored).expect("estado serializável")
}

pub(crate) fn load<T: DeserializeOwned>(kind: &str, bytes: &[u8]) -> Result<T, ErrorCode> {
    let stored: Stored<T> = serde_json::from_slice(bytes).map_err(|_| ErrorCode::Protocol)?;
    if stored.format != STORED_FORMAT || stored.kind != kind {
        return Err(ErrorCode::Protocol);
    }
    Ok(stored.data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::tests::*;
    use crate::sheet::FieldValue;
    use crate::view::view_for;

    #[test]
    fn decode_rejects_hostile_bytes() {
        let nested = "[".repeat(100_000);
        let deep_command = format!(
            r#"{{"v":1,"campaign":"{}","body":{{"command":{{"id":"{}","command":{{"type":"set_template","template":{}{}}}}}}}}}"#,
            id(1),
            id(2),
            "[".repeat(5000),
            "]".repeat(5000),
        );
        let huge = vec![b' '; MAX_MESSAGE_BYTES + 1];
        let cases: [&[u8]; 7] = [
            b"",
            b"\xff",
            b"[]",
            br#"{"v":2}"#,
            nested.as_bytes(),
            deep_command.as_bytes(),
            &huge,
        ];
        for bytes in cases {
            assert_eq!(decode(bytes).unwrap_err(), ErrorCode::Protocol);
        }
    }

    #[test]
    fn other_version_is_refused() {
        let envelope = Envelope {
            v: 2,
            campaign: id(1),
            body: Body::Hello { revision: 0 },
        };
        assert_eq!(decode(&encode(&envelope)).unwrap_err(), ErrorCode::Protocol);
    }

    #[test]
    fn view_with_awkward_numbers_roundtrips_exactly() {
        let mut view = view_for(&table(), who(A)).unwrap();
        let sheet = view.characters.get_mut(&id(10)).unwrap();
        for (n, value) in [
            0.1 + 0.2,
            1.0 / 3.0,
            123_456.789_012_345_67,
            5e-324,
            -999_999_999.999_999_9,
        ]
        .into_iter()
        .enumerate()
        {
            sheet
                .fields
                .insert(format!("f{n}"), FieldValue::Number(value));
        }
        let envelope = Envelope::new(view.campaign, Body::View { view });
        assert_eq!(decode(&encode(&envelope)).unwrap(), envelope);
    }

    #[test]
    fn stored_format_is_checked() {
        let bytes = save("authority", &7u8);
        assert_eq!(load::<u8>("authority", &bytes), Ok(7));
        assert_eq!(load::<u8>("replica", &bytes), Err(ErrorCode::Protocol));
        let future = br#"{"format":2,"kind":"authority","data":7}"#;
        assert_eq!(load::<u8>("authority", future), Err(ErrorCode::Protocol));
    }
}
