use cantinho_cloud::CloudError;
use cantinho_core::error::ErrorCode;
use cantinho_lan::LanError;
use serde::{Serialize, Serializer};

/// O que a tela recebe quando algo não dá certo: sempre um código estável.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Engine(ErrorCode),
    Lan(LanError),
    Cloud(CloudError),
    /// Restaurar apagaria uma campanha que já existe.
    Exists,
}

impl From<ErrorCode> for Error {
    fn from(code: ErrorCode) -> Error {
        Error::Engine(code)
    }
}

impl From<LanError> for Error {
    fn from(error: LanError) -> Error {
        match error {
            LanError::Storage => Error::Engine(ErrorCode::Storage),
            other => Error::Lan(other),
        }
    }
}

impl From<CloudError> for Error {
    fn from(error: CloudError) -> Error {
        Error::Cloud(error)
    }
}

impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Error::Engine(code) => code.serialize(serializer),
            Error::Lan(error) => error.serialize(serializer),
            Error::Cloud(error) => error.serialize(serializer),
            Error::Exists => serializer.serialize_str("exists"),
        }
    }
}
