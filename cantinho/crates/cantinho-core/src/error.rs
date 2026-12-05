use serde::{Deserialize, Serialize};

/// Códigos estáveis. O texto para o usuário fica na interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    NotMember,
    Forbidden,
    NotFound,
    Invalid,
    Full,
    Protocol,
    Storage,
}
