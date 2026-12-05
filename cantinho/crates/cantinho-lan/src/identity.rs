//! A identidade deste aparelho: uma chave Ed25519 guardada num arquivo, sem cifra.

use std::{fs, io::ErrorKind, io::Write, path::Path};

use cantinho_core::id::PlayerId;
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use sha2::{Digest, Sha256};

use crate::LanError;

const FILE: &str = "identity.key";

pub struct Identity(SigningKey);

fn random_key() -> Result<[u8; 32], LanError> {
    let mut seed = [0; 32];
    getrandom::fill(&mut seed).map_err(|_| LanError::Io)?;
    Ok(seed)
}

impl Identity {
    /// Um arquivo estragado nunca é trocado calado: seria virar outra pessoa.
    pub fn load_or_create(dir: &Path) -> Result<Identity, LanError> {
        fs::create_dir_all(dir).map_err(|_| LanError::Storage)?;
        let path = dir.join(FILE);
        match fs::read(&path) {
            Ok(bytes) => {
                let seed: [u8; 32] = bytes.try_into().map_err(|_| LanError::Storage)?;
                Ok(Identity(SigningKey::from_bytes(&seed)))
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {
                let seed = random_key()?;
                let mut file = fs::File::create_new(&path).map_err(|_| LanError::Storage)?;
                file.write_all(&seed)
                    .and_then(|()| file.sync_all())
                    .map_err(|_| LanError::Storage)?;
                Ok(Identity(SigningKey::from_bytes(&seed)))
            }
            Err(_) => Err(LanError::Storage),
        }
    }

    /// Só na memória, para testes.
    pub fn temporary() -> Identity {
        Identity(SigningKey::from_bytes(
            &random_key().expect("sorteio do sistema"),
        ))
    }

    pub fn id(&self) -> PlayerId {
        PlayerId::from_bytes(self.0.verifying_key().to_bytes())
    }

    pub fn sign(&self, message: &[u8]) -> [u8; 64] {
        self.0.sign(message).to_bytes()
    }
}

pub fn verify(id: PlayerId, message: &[u8], signature: &[u8; 64]) -> bool {
    VerifyingKey::from_bytes(id.as_bytes()).is_ok_and(|key| {
        // a estrita recusa chaves fracas, para as quais há assinaturas sem chave privada
        key.verify_strict(message, &Signature::from_bytes(signature))
            .is_ok()
    })
}

/// O que o código de entrada leva para reconhecer o mestre.
pub fn fingerprint(id: PlayerId) -> [u8; 10] {
    let mut out = [0; 10];
    out.copy_from_slice(&Sha256::digest(id.as_bytes())[..10]);
    out
}

/// Número curto que mestre e jogador comparam antes da aceitação.
pub fn short_number(id: PlayerId) -> String {
    let print = fingerprint(id);
    let n = u32::from_be_bytes([print[0], print[1], print[2], print[3]]) % 100_000_000;
    format!("{:04}-{:04}", n / 10_000, n % 10_000)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Dir;

    #[test]
    fn identity_is_stable_across_reopen() {
        let dir = Dir::new();
        let first = Identity::load_or_create(&dir.0).unwrap().id();
        assert_eq!(Identity::load_or_create(&dir.0).unwrap().id(), first);
        assert_ne!(Identity::load_or_create(&Dir::new().0).unwrap().id(), first);
    }

    #[test]
    fn damaged_key_file_is_not_overwritten() {
        let dir = Dir::new();
        std::fs::create_dir_all(&dir.0).unwrap();
        std::fs::write(dir.0.join("identity.key"), b"curto").unwrap();
        assert_eq!(
            Identity::load_or_create(&dir.0).err(),
            Some(LanError::Storage)
        );
        assert_eq!(std::fs::read(dir.0.join("identity.key")).unwrap(), b"curto");
    }

    #[test]
    fn signature_only_verifies_for_its_owner_and_message() {
        let (a, b) = (Identity::temporary(), Identity::temporary());
        let signature = a.sign(b"oi");
        assert!(verify(a.id(), b"oi", &signature));
        assert!(!verify(b.id(), b"oi", &signature));
        assert!(!verify(a.id(), b"ai", &signature));
        assert!(!verify(PlayerId::from_bytes([0xff; 32]), b"oi", &signature));
    }

    /// Com a chave "ponto identidade", uma assinatura fixa valeria para qualquer mensagem.
    #[test]
    fn weak_keys_are_refused() {
        let mut weak = [0; 32];
        weak[0] = 1;
        let mut signature = [0; 64];
        signature[0] = 1;
        assert!(!verify(PlayerId::from_bytes(weak), b"oi", &signature));
    }

    #[test]
    fn short_number_has_8_digits() {
        let number = short_number(Identity::temporary().id());
        assert_eq!(number.len(), 9);
        assert!(number.chars().enumerate().all(|(i, c)| if i == 4 {
            c == '-'
        } else {
            c.is_ascii_digit()
        }));
    }
}
