use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use sha2::{Digest, Sha256};

use crate::{CloudError, Provider};

pub fn secret() -> Result<String, CloudError> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|_| CloudError::Storage)?;
    Ok(B64.encode(bytes))
}

pub fn challenge(verifier: &str) -> String {
    B64.encode(Sha256::digest(verifier.as_bytes()))
}

pub fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

pub fn authorize_url(base: &str, p: Provider, redirect: &str, challenge: &str) -> String {
    let provider = match p {
        Provider::Google => "google",
        Provider::Discord => "discord",
    };
    format!(
        "{base}/auth/v1/authorize?provider={provider}&redirect_to={}&code_challenge={challenge}&code_challenge_method=s256",
        encode(redirect)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn challenge_matches_rfc7636() {
        assert_eq!(
            challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn authorize_url_encodes_redirect() {
        let url = authorize_url(
            "https://x.supabase.co",
            Provider::Discord,
            "http://127.0.0.1:5123/callback",
            "abc",
        );
        assert!(url.starts_with("https://x.supabase.co/auth/v1/authorize?"));
        assert!(url.contains("provider=discord"));
        assert!(url.contains("code_challenge_method=s256"));
        assert!(url.contains("redirect_to=http%3A%2F%2F127.0.0.1%3A5123%2Fcallback"));
    }
}
