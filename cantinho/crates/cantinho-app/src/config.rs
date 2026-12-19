//! Preferências deste aparelho, em `config.json`.

use std::{
    collections::BTreeMap,
    fs,
    io::{ErrorKind, Write},
    ops::Deref,
    path::{Path, PathBuf},
};

use cantinho_core::{error::ErrorCode, id::Id};
use serde::{Deserialize, Serialize};

use crate::Error;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Data {
    pub name: Option<String>,
    /// O último código com que se entrou em cada mesa.
    pub codes: BTreeMap<Id, String>,
    /// A porta de cada mesa aberta, para o código continuar valendo.
    pub ports: BTreeMap<Id, u16>,
    /// A chave do mestre de cada mesa da internet em que se entrou.
    pub online: BTreeMap<Id, String>,
    /// O convite em vigor de cada mesa minha; o servidor só guarda o hash.
    pub invites: BTreeMap<Id, String>,
}

pub struct Config {
    file: PathBuf,
    data: Data,
}

impl Deref for Config {
    type Target = Data;
    fn deref(&self) -> &Data {
        &self.data
    }
}

impl Config {
    /// Um arquivo estragado nunca é trocado calado.
    pub fn load(dir: &Path) -> Result<Config, Error> {
        let file = dir.join("config.json");
        let data = match fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| ErrorCode::Storage)?,
            Err(error) if error.kind() == ErrorKind::NotFound => Data::default(),
            Err(_) => return Err(ErrorCode::Storage.into()),
        };
        Ok(Config { file, data })
    }

    /// Grava antes de adotar.
    pub fn change(&mut self, act: impl FnOnce(&mut Data)) -> Result<(), Error> {
        let mut next = self.data.clone();
        act(&mut next);
        let bytes = serde_json::to_vec_pretty(&next).map_err(|_| ErrorCode::Storage)?;
        write(&self.file, &bytes).map_err(|_| ErrorCode::Storage)?;
        self.data = next;
        Ok(())
    }
}

pub(crate) fn write(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let temporary = file.with_extension("json.tmp");
    let mut out = fs::File::create(&temporary)?;
    out.write_all(bytes)?;
    out.sync_all()?;
    drop(out);
    fs::rename(&temporary, file)
}
