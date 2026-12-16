//! Onde a sessão fica guardada. O PC usa o cofre do Windows; o Android, a pasta privada do app.

use std::{fs, io::ErrorKind, path::PathBuf};

use crate::CloudError;

pub trait SecretStore: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>, CloudError>;
    /// `None` apaga.
    fn set(&self, key: &str, value: Option<&str>) -> Result<(), CloudError>;
}

pub struct FileSecrets(PathBuf);

impl FileSecrets {
    pub fn new(dir: PathBuf) -> FileSecrets {
        FileSecrets(dir)
    }
}

impl SecretStore for FileSecrets {
    fn get(&self, key: &str) -> Result<Option<String>, CloudError> {
        match fs::read_to_string(self.0.join(format!("conta-{key}.json"))) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(_) => Err(CloudError::Storage),
        }
    }

    fn set(&self, key: &str, value: Option<&str>) -> Result<(), CloudError> {
        let file = self.0.join(format!("conta-{key}.json"));
        let result = match value {
            Some(text) => {
                let temporary = file.with_extension("tmp");
                fs::write(&temporary, text).and_then(|()| fs::rename(&temporary, &file))
            }
            None => match fs::remove_file(&file) {
                Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
                other => other,
            },
        };
        result.map_err(|_| CloudError::Storage)
    }
}
