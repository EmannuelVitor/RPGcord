//! Bancada de testes: um mestre e dois jogadores no mesmo processo, ligados por uma rede de mentira.
//! Nada aqui faz parte do app final.
#![forbid(unsafe_code)]

pub mod net;

use std::{
    collections::VecDeque,
    io::ErrorKind,
    path::{Path, PathBuf},
};

use base64::{engine::general_purpose::STANDARD, Engine};
use cantinho_core::{
    command::Command,
    error::ErrorCode,
    id::{Id, PlayerId},
    presets::presets,
    protocol::Event,
};
use cantinho_host::{Clock, Host, OsEntropy, SystemClock};
use cantinho_store::{FileStore, MemoryStore, Storage};
use serde_json::{json, Map, Value};

type Device = Host<Box<dyn Storage>, SystemClock, OsEntropy>;

const NAMES: [&str; 3] = ["mestre", "ana", "beto"];
const GM: usize = 0;
const LOG_LINES: usize = 60;

struct Actor {
    id: PlayerId,
    online: bool,
    device: Device,
}

pub struct Lab {
    actors: Vec<Actor>,
    campaign: Id,
    log: VecDeque<String>,
    messages: u64,
    bytes: u64,
    backup: Option<Vec<u8>>,
    /// Onde a mesa é salva; sem pasta, fica só na memória.
    dir: Option<PathBuf>,
}

fn code(error: ErrorCode) -> String {
    serde_json::to_value(error)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_else(|| "protocol".into())
}

fn player(index: usize) -> PlayerId {
    PlayerId::from_bytes([index as u8 + 1; 32])
}

/// Cada aparelho tem a sua pasta.
fn device(dir: Option<&Path>, index: usize) -> Result<Device, String> {
    let store: Box<dyn Storage> = match dir {
        Some(dir) => {
            Box::new(FileStore::open(dir.join(NAMES[index])).map_err(|_| code(ErrorCode::Storage))?)
        }
        None => Box::new(MemoryStore::default()),
    };
    Host::open(player(index), store, SystemClock, OsEntropy).map_err(code)
}

fn wipe(dir: Option<&Path>, index: usize) -> Result<(), String> {
    match dir.map(|dir| std::fs::remove_dir_all(dir.join(NAMES[index]))) {
        Some(Err(error)) if error.kind() != ErrorKind::NotFound => Err(code(ErrorCode::Storage)),
        _ => Ok(()),
    }
}

/// Cria a mesa de teste com os dois jogadores.
fn set_table(actors: &mut [Actor]) -> Result<Id, String> {
    let gm = &mut actors[GM].device;
    let campaign = gm
        .create_campaign("Mestre", "Mesa de teste", "Ambiente de testes")
        .map_err(code)?;
    for (index, name) in [(1, "Ana"), (2, "Beto")] {
        let add = Command::AddMember {
            player: player(index),
            name: name.into(),
        };
        gm.execute(campaign, add).map_err(code)?;
    }
    for actor in actors.iter_mut().skip(1) {
        actor
            .device
            .join_campaign(campaign, player(GM))
            .map_err(code)?;
    }
    Ok(campaign)
}

fn find(name: &str) -> Result<usize, String> {
    NAMES
        .iter()
        .position(|n| *n == name)
        .ok_or_else(|| code(ErrorCode::NotFound))
}

/// `"id": "new"` vira um ID novo.
fn parse_command(mut command: Value, fresh: Id) -> Result<Command, String> {
    if command.get("id").and_then(Value::as_str) == Some("new") {
        command["id"] = json!(fresh);
    }
    serde_json::from_value(command).map_err(|_| code(ErrorCode::Invalid))
}

/// O que vale uma linha no registro.
fn event_line(event: &Event) -> Option<String> {
    match event {
        Event::CommandDone {
            error: Some(error), ..
        } => Some(format!("comando recusado ({})", code(*error))),
        Event::Removed { .. } => Some("removido da mesa".into()),
        Event::CommandDone { .. } | Event::Changed { .. } => None,
    }
}

fn push_line(log: &mut VecDeque<String>, line: String) {
    log.push_back(line);
    while log.len() > LOG_LINES {
        log.pop_front();
    }
}

fn image_url(bytes: &[u8]) -> String {
    format!("data:image/webp;base64,{}", STANDARD.encode(bytes))
}

fn add_image<S: Storage, C: Clock, E: cantinho_core::env::Entropy>(
    host: &mut Host<S, C, E>,
    data: &str,
    width: u16,
    height: u16,
) -> Result<Value, String> {
    let bytes = STANDARD
        .decode(data)
        .map_err(|_| code(ErrorCode::Invalid))?;
    let image = host.add_image(&bytes, width, height).map_err(code)?;
    Ok(json!(image))
}

fn presets_json() -> Vec<Value> {
    presets()
        .iter()
        .map(|p| json!({"id": p.id, "name": p.name}))
        .collect()
}

impl Lab {
    /// Mesa só na memória.
    pub fn new() -> Result<Lab, String> {
        Lab::start(None)
    }

    /// Mesa salva em `dir`: reabre a que houver, ou cria uma.
    pub fn open(dir: impl Into<PathBuf>) -> Result<Lab, String> {
        Lab::start(Some(dir.into()))
    }

    /// Apaga a mesa, inclusive do disco, e cria outra.
    pub fn reset(&mut self) -> Result<(), String> {
        for index in 0..NAMES.len() {
            wipe(self.dir.as_deref(), index)?;
        }
        *self = Lab::start(self.dir.clone())?;
        Ok(())
    }

    pub fn warn(&mut self, line: &str) {
        self.note_log(line.to_string());
    }

    fn start(dir: Option<PathBuf>) -> Result<Lab, String> {
        let mut actors = Vec::new();
        for index in 0..NAMES.len() {
            actors.push(Actor {
                id: player(index),
                online: true,
                device: device(dir.as_deref(), index)?,
            });
        }
        let campaign = match actors[GM].device.campaigns().first() {
            Some(saved) if saved.damaged => return Err(code(ErrorCode::Storage)),
            Some(saved) => saved.campaign,
            None => set_table(&mut actors)?,
        };
        let mut lab = Lab {
            actors,
            campaign,
            log: VecDeque::new(),
            messages: 0,
            bytes: 0,
            backup: None,
            dir,
        };
        lab.connect();
        lab.pump();
        lab.log.clear();
        Ok(lab)
    }

    /// Um comando em JSON, como as telas vão mandar. `"id": "new"` vira um ID novo.
    pub fn execute(&mut self, who: &str, command: Value) -> Result<(), String> {
        let index = find(who)?;
        let fresh = self.actors[index].device.new_id();
        let command = parse_command(command, fresh)?;
        let result = self.actors[index].device.execute(self.campaign, command);
        self.pump();
        result.map(|_| ()).map_err(code)
    }

    pub fn note(
        &mut self,
        who: &str,
        content: &str,
        with_gm: bool,
        with: &[String],
    ) -> Result<(), String> {
        let index = find(who)?;
        let with = with
            .iter()
            .map(|name| find(name).map(player))
            .collect::<Result<_, _>>()?;
        let result = self.actors[index]
            .device
            .save_note(self.campaign, content, with_gm, with);
        self.pump();
        result.map_err(code)
    }

    pub fn set_online(&mut self, who: &str, online: bool) -> Result<(), String> {
        let index = find(who)?;
        self.actors[index].online = online;
        if online {
            self.connect();
        }
        self.pump();
        Ok(())
    }

    /// Uma imagem já em WebP, em base64, para o mestre usar no mapa.
    pub fn add_image(&mut self, data: &str, width: u16, height: u16) -> Result<Value, String> {
        add_image(&mut self.actors[GM].device, data, width, height)
    }

    /// A imagem como o aparelho desta pessoa a tem, se já a recebeu.
    pub fn image(&self, who: &str, hash: &str) -> Result<Option<String>, String> {
        let bytes = self.actors[find(who)?].device.image(hash);
        Ok(bytes.map(|bytes| image_url(&bytes)))
    }

    pub fn backup(&mut self) -> Result<(), String> {
        let bytes = self.actors[GM]
            .device
            .export_backup(self.campaign)
            .map_err(code)?;
        self.note_log(format!("cópia de segurança: {} bytes", bytes.len()));
        self.backup = Some(bytes);
        Ok(())
    }

    /// Joga fora o aparelho do mestre e restaura a última cópia num aparelho vazio.
    pub fn restore_on_new_device(&mut self) -> Result<(), String> {
        let bytes = self
            .backup
            .clone()
            .ok_or_else(|| code(ErrorCode::NotFound))?;
        wipe(self.dir.as_deref(), GM)?;
        let mut fresh = device(self.dir.as_deref(), GM)?;
        fresh.restore_backup(&bytes, false).map_err(code)?;
        self.actors[GM].device = fresh;
        self.pump();
        self.connect();
        self.pump();
        self.note_log("mestre restaurado num aparelho novo".into());
        Ok(())
    }

    /// Tudo o que a tela da bancada mostra.
    pub fn state(&self) -> Value {
        let actors: Map<String, Value> = NAMES
            .iter()
            .zip(&self.actors)
            .map(|(name, actor)| {
                let value = json!({
                    "id": actor.id,
                    "online": actor.online,
                    "snapshot": actor.device.snapshot(self.campaign),
                });
                (name.to_string(), value)
            })
            .collect();
        let people: Map<String, Value> = NAMES
            .iter()
            .zip(["Mestre", "Ana", "Beto"])
            .zip(&self.actors)
            .map(|((key, label), actor)| (key.to_string(), json!({"id": actor.id, "label": label})))
            .collect();
        json!({
            "actors": actors,
            "people": people,
            "presets": presets_json(),
            "log": self.log,
            "traffic": {"messages": self.messages, "bytes": self.bytes},
            "has_backup": self.backup.is_some(),
        })
    }

    /// Avisa os jogadores ligados de que o mestre está alcançável.
    fn connect(&mut self) {
        if !self.actors[GM].online {
            return;
        }
        for actor in self.actors.iter_mut().skip(1).filter(|a| a.online) {
            if let Err(error) = actor.device.peer_connected(player(GM)) {
                self.log.push_back(code(error));
            }
        }
    }

    /// Entrega o que está nas caixas de saída. O que envolve quem está desligado se perde.
    fn pump(&mut self) {
        // o teto impede que um defeito de laço congele a janela
        for _ in 0..200 {
            let mut queue = Vec::new();
            for actor in &mut self.actors {
                let from = actor.id;
                queue.extend(actor.device.take_outbox().into_iter().map(|o| (from, o)));
            }
            self.collect_events();
            if queue.is_empty() {
                return;
            }
            for (from, message) in queue {
                let online = |id| self.actors.iter().any(|a| a.id == id && a.online);
                if !online(from) || !online(message.to) {
                    continue;
                }
                self.messages += 1;
                self.bytes += message.bytes.len() as u64;
                if let Some(to) = self.actors.iter_mut().find(|a| a.id == message.to) {
                    if let Err(error) = to.device.receive(from, &message.bytes) {
                        self.note_log(format!("entrega recusada: {}", code(error)));
                    }
                }
            }
        }
        self.note_log("ATENÇÃO: as mensagens não pararam depois de 200 rodadas".into());
    }

    fn collect_events(&mut self) {
        let mut lines = Vec::new();
        for (name, actor) in NAMES.iter().zip(&mut self.actors) {
            let events = actor.device.take_events();
            lines.extend(
                events
                    .iter()
                    .filter_map(event_line)
                    .map(|line| format!("{name}: {line}")),
            );
        }
        for line in lines {
            self.note_log(line);
        }
    }

    fn note_log(&mut self, line: String) {
        push_line(&mut self.log, line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn view<'a>(state: &'a Value, who: &str) -> &'a Value {
        &state["actors"][who]["snapshot"]["view"]
    }

    #[test]
    fn starts_with_three_people_at_the_table() {
        let state = Lab::new().unwrap().state();
        for who in ["mestre", "ana", "beto"] {
            assert_eq!(
                view(&state, who)["members"].as_object().unwrap().len(),
                3,
                "{who}"
            );
            assert_eq!(state["actors"][who]["online"], json!(true));
        }
        assert_eq!(state["presets"].as_array().unwrap().len(), 6);
    }

    #[test]
    fn offline_player_queues_and_catches_up() {
        let mut lab = Lab::new().unwrap();
        lab.set_online("ana", false).unwrap();
        let roll =
            json!({"type":"roll","spec":{"sides":20,"quantity":1,"modifier":0,"mode":"sum"}});
        lab.execute("ana", roll).unwrap();
        let state = lab.state();
        assert_eq!(
            state["actors"]["ana"]["snapshot"]["pending"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert!(view(&state, "mestre")["rolls"]
            .as_array()
            .unwrap()
            .is_empty());
        lab.set_online("ana", true).unwrap();
        let state = lab.state();
        assert_eq!(view(&state, "beto")["rolls"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn offline_master_holds_everyone_until_back() {
        let mut lab = Lab::new().unwrap();
        lab.set_online("mestre", false).unwrap();
        lab.execute(
            "beto",
            json!({"type":"create_character","id":"new","owner":null,"name":"Bru","fields":{}}),
        )
        .unwrap();
        assert!(view(&lab.state(), "mestre")["characters"]
            .as_object()
            .unwrap()
            .is_empty());
        lab.set_online("mestre", true).unwrap();
        assert_eq!(
            view(&lab.state(), "ana")["characters"]
                .as_object()
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn notes_reach_only_the_chosen_people() {
        let mut lab = Lab::new().unwrap();
        lab.note("ana", "oi", false, &["beto".into()]).unwrap();
        let state = lab.state();
        assert_eq!(view(&state, "beto")["notes"].as_object().unwrap().len(), 1);
        assert!(view(&state, "mestre")["notes"]
            .as_object()
            .unwrap()
            .is_empty());
    }

    #[test]
    fn refusals_and_bad_input_come_back_as_codes() {
        let mut lab = Lab::new().unwrap();
        lab.execute("ana", json!({"type":"set_journal","content":"x"}))
            .unwrap();
        assert!(lab.state()["log"].to_string().contains("forbidden"));
        assert_eq!(
            lab.execute("mestre", json!({"type":"?"})),
            Err("invalid".into())
        );
        assert_eq!(
            lab.execute("ninguem", json!({"type":"leave"})),
            Err("not_found".into())
        );
    }

    #[test]
    fn backup_restores_on_a_new_master_device() {
        let mut lab = Lab::new().unwrap();
        lab.execute("mestre", json!({"type":"set_journal","content":"dia 1"}))
            .unwrap();
        assert_eq!(lab.restore_on_new_device(), Err("not_found".into()));
        lab.backup().unwrap();
        lab.execute("mestre", json!({"type":"set_journal","content":"dia 2"}))
            .unwrap();
        lab.restore_on_new_device().unwrap();
        assert_eq!(view(&lab.state(), "ana")["journal"], json!("dia 1"));
    }

    #[test]
    fn a_map_image_reaches_players_when_they_are_back() {
        let mut lab = Lab::new().unwrap();
        let webp = STANDARD.encode(b"RIFF    WEBPmapa");
        assert_eq!(lab.add_image("@@", 8, 8), Err("invalid".into()));
        let image = lab.add_image(&webp, 800, 600).unwrap();
        lab.set_online("ana", false).unwrap();
        let hash = image["hash"].as_str().unwrap().to_string();
        lab.execute(
            "mestre",
            json!({"type":"set_scene","scene":{"image": image}}),
        )
        .unwrap();
        assert_eq!(
            lab.image("beto", &hash).unwrap(),
            Some(format!("data:image/webp;base64,{webp}"))
        );
        assert_eq!(lab.image("ana", &hash).unwrap(), None);
        lab.set_online("ana", true).unwrap();
        assert!(lab.image("ana", &hash).unwrap().is_some());
    }

    /// Pasta temporária apagada ao fim do teste.
    struct Dir(PathBuf);
    impl Dir {
        fn new(name: &str) -> Dir {
            let path =
                std::env::temp_dir().join(format!("cantinho-lab-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            Dir(path)
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn journal(lab: &Lab, who: &str) -> Value {
        view(&lab.state(), who)["journal"].clone()
    }

    #[test]
    fn the_table_survives_closing_the_window() {
        let dir = Dir::new("reabrir");
        let mut lab = Lab::open(&dir.0).unwrap();
        lab.execute("mestre", json!({"type":"set_journal","content":"dia 1"}))
            .unwrap();
        let image = lab
            .add_image(&STANDARD.encode(b"RIFF    WEBPmapa"), 8, 8)
            .unwrap();
        lab.execute(
            "mestre",
            json!({"type":"set_scene","scene":{"image": image}}),
        )
        .unwrap();
        drop(lab);
        let lab = Lab::open(&dir.0).unwrap();
        assert_eq!(journal(&lab, "ana"), json!("dia 1"));
        assert!(lab
            .image("beto", image["hash"].as_str().unwrap())
            .unwrap()
            .is_some());
        assert_eq!(
            view(&lab.state(), "mestre")["members"]
                .as_object()
                .unwrap()
                .len(),
            3
        );
    }

    #[test]
    fn reset_and_new_master_device_also_work_on_disk() {
        let dir = Dir::new("recomecar");
        let mut lab = Lab::open(&dir.0).unwrap();
        lab.execute("mestre", json!({"type":"set_journal","content":"dia 1"}))
            .unwrap();
        lab.backup().unwrap();
        lab.restore_on_new_device().unwrap();
        assert_eq!(journal(&lab, "ana"), json!("dia 1"));
        lab.reset().unwrap();
        assert_eq!(journal(&lab, "ana"), json!(""));
        drop(lab);
        assert_eq!(journal(&Lab::open(&dir.0).unwrap(), "mestre"), json!(""));
    }
}
