//! A bancada em modo de rede: uma pessoa só, jogando com outro processo ou outro PC.

use std::{
    collections::VecDeque,
    net::{Ipv4Addr, SocketAddrV4, UdpSocket},
    path::Path,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use cantinho_core::{command::Command, error::ErrorCode, id::PlayerId};
use cantinho_host::{Host, OsEntropy, SystemClock};
use cantinho_lan::{
    code::Code,
    identity::{short_number, Identity},
    is_local, LanError, Master, Player, Shared, Status,
};
use cantinho_store::{FileStore, Storage};
use serde_json::{json, Map, Value};

use crate::{code, event_line, image_url, parse_command, presets_json, push_line};

type Store = Box<dyn Storage>;
type Device = Shared<Store, SystemClock, OsEntropy>;

enum Role {
    Master(Master<Store, SystemClock, OsEntropy>),
    Player(Player<Store, SystemClock, OsEntropy>),
}

pub struct NetLab {
    host: Device,
    me: Arc<Identity>,
    role: Role,
    /// O endereço que vai no código, no modo mestre.
    advertise: Ipv4Addr,
    log: VecDeque<String>,
}

fn lan(error: LanError) -> String {
    serde_json::to_value(error)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_else(|| "io".into())
}

fn open(dir: &Path) -> Result<(Arc<Identity>, Device), String> {
    let me = Arc::new(Identity::load_or_create(dir).map_err(lan)?);
    let store: Store =
        Box::new(FileStore::open(dir.join("dados")).map_err(|_| lan(LanError::Storage))?);
    let host = Host::open(me.id(), store, SystemClock, OsEntropy).map_err(code)?;
    Ok((me, Arc::new(Mutex::new(host))))
}

/// O endereço deste PC na rede local, sem enviar nada; sem rede, só ele mesmo.
pub fn local_address() -> Ipv4Addr {
    let found = UdpSocket::bind("0.0.0.0:0").and_then(|socket| {
        socket.connect("10.254.254.254:9")?;
        socket.local_addr()
    });
    match found.map(|address| address.ip()) {
        Ok(std::net::IpAddr::V4(ip)) if is_local(ip) => ip,
        _ => Ipv4Addr::LOCALHOST,
    }
}

impl NetLab {
    /// Abre a mesa do mestre. Em `127.0.0.1` só este PC alcança; em outro endereço, a rede local.
    pub fn master(dir: &Path, name: &str, advertise: Ipv4Addr) -> Result<NetLab, String> {
        let dir = dir.join("rede-mestre");
        let (me, host) = open(&dir)?;
        let campaign = {
            let mut host = host.lock().unwrap_or_else(PoisonError::into_inner);
            match host.campaigns().iter().find(|c| c.is_gm) {
                Some(saved) => saved.campaign,
                None => host
                    .create_campaign(name, "Mesa na rede", "Ambiente de testes")
                    .map_err(code)?,
            }
        };
        // a porta é guardada para o código continuar valendo
        let file = dir.join("porta.txt");
        let port = std::fs::read_to_string(&file)
            .ok()
            .and_then(|text| text.trim().parse().ok())
            .unwrap_or(0);
        let listen = if advertise.is_loopback() {
            advertise
        } else {
            Ipv4Addr::UNSPECIFIED
        };
        let master = Master::open(
            host.clone(),
            me.clone(),
            campaign,
            name,
            SocketAddrV4::new(listen, port),
        )
        .map_err(lan)?;
        let chosen = Code::parse(&master.code(advertise))
            .map_err(lan)?
            .addr
            .port();
        std::fs::write(&file, chosen.to_string()).map_err(|_| lan(LanError::Storage))?;
        Ok(NetLab {
            host,
            me,
            role: Role::Master(master),
            advertise,
            log: VecDeque::new(),
        })
    }

    pub fn player(dir: &Path, name: &str, invite: &str) -> Result<NetLab, String> {
        let (me, host) = open(&dir.join("rede-jogador"))?;
        let player = Player::join(host.clone(), me.clone(), name, invite).map_err(lan)?;
        Ok(NetLab {
            host,
            me,
            role: Role::Player(player),
            advertise: Ipv4Addr::LOCALHOST,
            log: VecDeque::new(),
        })
    }

    fn host(&self) -> MutexGuard<'_, Host<Store, SystemClock, OsEntropy>> {
        self.host.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn flush(&self) {
        match &self.role {
            Role::Master(master) => master.flush(),
            Role::Player(player) => player.flush(),
        }
    }

    /// A campanha desta janela: a minha, ou a que o mestre me abriu.
    fn campaign(&self) -> Result<cantinho_core::id::Id, String> {
        if let Role::Player(player) = &self.role {
            if let Status::Online { campaign } = player.status() {
                return Ok(campaign);
            }
        }
        let master = matches!(self.role, Role::Master(_));
        self.host()
            .campaigns()
            .iter()
            .find(|c| c.is_gm == master)
            .map(|c| c.campaign)
            .ok_or_else(|| code(ErrorCode::NotFound))
    }

    pub fn execute(&mut self, command: Value) -> Result<(), String> {
        let campaign = self.campaign()?;
        let result = {
            let mut host = self.host();
            let id = host.new_id();
            let command: Command = parse_command(command, id)?;
            host.execute(campaign, command)
        };
        self.flush();
        result.map(|_| ()).map_err(code)
    }

    /// `with` traz as chaves da tela: `mestre` ou o ID de alguém.
    pub fn note(&mut self, content: &str, with_gm: bool, with: &[String]) -> Result<(), String> {
        let campaign = self.campaign()?;
        let with = with
            .iter()
            .map(|id| PlayerId::parse(id).ok_or_else(|| code(ErrorCode::Invalid)))
            .collect::<Result<_, _>>()?;
        let result = self.host().save_note(campaign, content, with_gm, with);
        self.flush();
        result.map_err(code)
    }

    pub fn add_image(&mut self, data: &str, width: u16, height: u16) -> Result<Value, String> {
        crate::add_image(&mut self.host(), data, width, height)
    }

    pub fn image(&self, hash: &str) -> Option<String> {
        self.host().image(hash).map(|bytes| image_url(&bytes))
    }

    pub fn accept(&mut self, id: &str) -> Result<(), String> {
        self.decide(id, true)
    }

    pub fn reject(&mut self, id: &str) -> Result<(), String> {
        self.decide(id, false)
    }

    fn decide(&mut self, id: &str, yes: bool) -> Result<(), String> {
        let id = PlayerId::parse(id).ok_or_else(|| code(ErrorCode::Invalid))?;
        let Role::Master(master) = &self.role else {
            return Err(code(ErrorCode::Forbidden));
        };
        if yes {
            master.accept(id).map_err(lan)
        } else {
            master.reject(id).map_err(lan)
        }
    }

    /// No mesmo formato da bancada simulada, com uma pessoa só e os dados da ligação.
    pub fn state(&mut self) -> Value {
        let is_master = matches!(self.role, Role::Master(_));
        let my_key = if is_master { "mestre" } else { "eu" };
        let campaign = self.campaign().ok();
        let (snapshot, events) = {
            let mut host = self.host();
            let snapshot = campaign.and_then(|campaign| host.snapshot(campaign));
            (snapshot, host.take_events())
        };
        for line in events.iter().filter_map(event_line) {
            push_line(&mut self.log, line);
        }
        let mut people = Map::new();
        if let Some(view) = snapshot.as_ref().and_then(|s| s.view.as_ref()) {
            for (id, member) in &view.members {
                let key = if *id == view.gm {
                    "mestre".to_string()
                } else if *id == self.me.id() {
                    my_key.to_string()
                } else {
                    id.to_string()
                };
                people.insert(key, json!({"id": id, "label": member.name}));
            }
        }
        let net = match &self.role {
            Role::Master(master) => json!({
                "role": "mestre",
                "code": master.code(self.advertise),
                "waiting": master.waiting(),
                "connected": master.connected(),
            }),
            Role::Player(player) => json!({
                "role": "jogador",
                "status": player.status(),
                "number": short_number(self.me.id()),
            }),
        };
        let mine = json!({"id": self.me.id(), "online": true, "snapshot": snapshot});
        json!({
            "actors": Map::from_iter([(my_key.to_string(), mine)]),
            "people": people,
            "presets": presets_json(),
            "log": self.log,
            "traffic": {"messages": 0, "bytes": 0},
            "has_backup": false,
            "net": net,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    struct Dir(PathBuf);
    impl Dir {
        fn new() -> Dir {
            let path = std::env::temp_dir().join(format!("cantinho-net-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            Dir(path)
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn until(what: &str, mut ready: impl FnMut() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(15);
        while !ready() {
            assert!(Instant::now() < deadline, "não aconteceu: {what}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn rolls(lab: &mut NetLab, who: &str) -> usize {
        lab.state()["actors"][who]["snapshot"]["view"]["rolls"]
            .as_array()
            .map_or(0, Vec::len)
    }

    #[test]
    fn two_net_labs_play_over_loopback_and_resume() {
        let dir = Dir::new();
        let mut master = NetLab::master(&dir.0, "Mestra", Ipv4Addr::LOCALHOST).unwrap();
        let code = master.state()["net"]["code"].as_str().unwrap().to_string();
        let mut player = NetLab::player(&dir.0, "Ana", &code).unwrap();
        until("pedido", || {
            master.state()["net"]["waiting"][0]["name"] == "Ana"
        });
        let id = master.state()["net"]["waiting"][0]["id"]
            .as_str()
            .unwrap()
            .to_string();
        assert_eq!(
            player.state()["net"]["number"],
            master.state()["net"]["waiting"][0]["number"]
        );
        master.accept(&id).unwrap();
        until("mesa", || {
            player.state()["actors"]["eu"]["snapshot"]["view"].is_object()
        });
        let roll =
            json!({"type":"roll","spec":{"sides":20,"quantity":1,"modifier":0,"mode":"sum"}});
        player.execute(roll.clone()).unwrap();
        until("rolagem no mestre", || rolls(&mut master, "mestre") == 1);
        assert_eq!(player.state()["people"]["mestre"]["label"], "Mestra");

        drop(master);
        drop(player);
        let mut master = NetLab::master(&dir.0, "Mestra", Ipv4Addr::LOCALHOST).unwrap();
        assert_eq!(master.state()["net"]["code"], json!(code));
        let mut player = NetLab::player(&dir.0, "Ana", &code).unwrap();
        player.execute(roll).unwrap();
        until("sessão retomada", || {
            rolls(&mut master, "mestre") == 2 && rolls(&mut player, "eu") == 2
        });
    }
}
