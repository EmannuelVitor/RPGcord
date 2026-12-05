//! Gravação atômica de blocos de bytes por chave.
#![forbid(unsafe_code)]

use std::{
    collections::BTreeMap,
    fs,
    io::{ErrorKind, Write},
    path::PathBuf,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreError {
    BadKey,
    Io,
}

impl From<std::io::Error> for StoreError {
    fn from(_: std::io::Error) -> StoreError {
        StoreError::Io
    }
}

pub trait Storage: Send {
    fn load(&self, key: &str) -> Result<Option<Vec<u8>>, StoreError>;
    /// Ou grava o valor inteiro, ou mantém o anterior.
    fn save(&mut self, key: &str, bytes: &[u8]) -> Result<(), StoreError>;
    fn remove(&mut self, key: &str) -> Result<(), StoreError>;
    fn keys(&self) -> Result<Vec<String>, StoreError>;
}

/// Para quem escolhe o armazenamento só ao rodar.
impl Storage for Box<dyn Storage> {
    fn load(&self, key: &str) -> Result<Option<Vec<u8>>, StoreError> {
        (**self).load(key)
    }
    fn save(&mut self, key: &str, bytes: &[u8]) -> Result<(), StoreError> {
        (**self).save(key, bytes)
    }
    fn remove(&mut self, key: &str) -> Result<(), StoreError> {
        (**self).remove(key)
    }
    fn keys(&self) -> Result<Vec<String>, StoreError> {
        (**self).keys()
    }
}

fn valid(key: &str) -> bool {
    (1..=80).contains(&key.len())
        && key
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn check(key: &str) -> Result<(), StoreError> {
    valid(key).then_some(()).ok_or(StoreError::BadKey)
}

/// Um arquivo `<chave>.json` por chave.
#[derive(Debug)]
pub struct FileStore {
    dir: PathBuf,
}

impl FileStore {
    pub fn open(dir: impl Into<PathBuf>) -> Result<FileStore, StoreError> {
        let dir = dir.into();
        fs::create_dir_all(&dir)?;
        Ok(FileStore { dir })
    }

    fn path(&self, key: &str) -> Result<PathBuf, StoreError> {
        check(key)?;
        Ok(self.dir.join(format!("{key}.json")))
    }
}

impl Storage for FileStore {
    fn load(&self, key: &str) -> Result<Option<Vec<u8>>, StoreError> {
        match fs::read(self.path(key)?) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(_) => Err(StoreError::Io),
        }
    }

    fn save(&mut self, key: &str, bytes: &[u8]) -> Result<(), StoreError> {
        let path = self.path(key)?;
        let temporary = path.with_extension("json.tmp");
        let mut file = fs::File::create(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        // `rename` substitui o arquivo anterior de uma vez
        fs::rename(&temporary, &path)?;
        Ok(())
    }

    fn remove(&mut self, key: &str) -> Result<(), StoreError> {
        match fs::remove_file(self.path(key)?) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(StoreError::Io),
            _ => Ok(()),
        }
    }

    fn keys(&self) -> Result<Vec<String>, StoreError> {
        let mut keys = Vec::new();
        for entry in fs::read_dir(&self.dir)? {
            let name = entry?.file_name();
            if let Some(key) = name.to_str().and_then(|n| n.strip_suffix(".json")) {
                if valid(key) {
                    keys.push(key.to_string());
                }
            }
        }
        keys.sort();
        Ok(keys)
    }
}

/// Para testes.
#[derive(Debug, Default)]
pub struct MemoryStore(BTreeMap<String, Vec<u8>>);

impl Storage for MemoryStore {
    fn load(&self, key: &str) -> Result<Option<Vec<u8>>, StoreError> {
        check(key)?;
        Ok(self.0.get(key).cloned())
    }

    fn save(&mut self, key: &str, bytes: &[u8]) -> Result<(), StoreError> {
        check(key)?;
        self.0.insert(key.to_string(), bytes.to_vec());
        Ok(())
    }

    fn remove(&mut self, key: &str) -> Result<(), StoreError> {
        check(key)?;
        self.0.remove(key);
        Ok(())
    }

    fn keys(&self) -> Result<Vec<String>, StoreError> {
        Ok(self.0.keys().cloned().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    struct Dir(PathBuf);
    impl Dir {
        fn new() -> Dir {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("cantinho-store-{}-{n}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            Dir(path)
        }
        fn store(&self) -> FileStore {
            FileStore::open(&self.0).unwrap()
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn save_load_roundtrip() {
        let dir = Dir::new();
        dir.store().save("abc-1", b"um").unwrap();
        assert_eq!(
            dir.store().load("abc-1").unwrap().as_deref(),
            Some(&b"um"[..])
        );
        assert_eq!(dir.store().keys().unwrap(), ["abc-1"]);
    }

    #[test]
    fn overwrite_replaces_and_remove_deletes() {
        let dir = Dir::new();
        let mut store = dir.store();
        store.save("a", b"um").unwrap();
        store.save("a", b"dois").unwrap();
        assert_eq!(store.load("a").unwrap().as_deref(), Some(&b"dois"[..]));
        store.remove("a").unwrap();
        store.remove("a").unwrap();
        assert_eq!(store.load("a").unwrap(), None);
    }

    #[test]
    fn missing_is_none() {
        assert_eq!(Dir::new().store().load("nada").unwrap(), None);
    }

    #[test]
    fn bad_keys_rejected() {
        let dir = Dir::new();
        let mut store = dir.store();
        for key in ["", "../x", "A", "a.json", &"a".repeat(81)] {
            assert_eq!(store.save(key, b"x"), Err(StoreError::BadKey), "{key}");
            assert_eq!(store.load(key), Err(StoreError::BadKey));
            assert_eq!(store.remove(key), Err(StoreError::BadKey));
        }
        assert!(store.save(&"a".repeat(80), b"x").is_ok());
    }

    #[test]
    fn leftover_tmp_does_not_change_value() {
        let dir = Dir::new();
        let mut store = dir.store();
        store.save("a", b"um").unwrap();
        fs::write(dir.0.join("a.json.tmp"), b"pela metade").unwrap();
        fs::write(dir.0.join("Estranho.json"), b"x").unwrap();
        assert_eq!(store.load("a").unwrap().as_deref(), Some(&b"um"[..]));
        assert_eq!(store.keys().unwrap(), ["a"]);
    }

    #[test]
    fn failed_save_keeps_previous() {
        let dir = Dir::new();
        let mut store = dir.store();
        store.save("a", b"um").unwrap();
        fs::create_dir(dir.0.join("a.json.tmp")).unwrap();
        assert_eq!(store.save("a", b"dois"), Err(StoreError::Io));
        assert_eq!(store.load("a").unwrap().as_deref(), Some(&b"um"[..]));
    }

    #[test]
    fn memory_store_behaves_the_same() {
        let mut store = MemoryStore::default();
        assert_eq!(store.save("A", b"x"), Err(StoreError::BadKey));
        store.save("a", b"x").unwrap();
        assert_eq!(store.keys().unwrap(), ["a"]);
        store.remove("a").unwrap();
        assert_eq!(store.load("a").unwrap(), None);
    }
}
