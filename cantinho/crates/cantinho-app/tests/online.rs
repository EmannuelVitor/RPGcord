//! A mesa pela internet, com um servidor e uma rede de mentira, em memória.

mod common;

use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    io::{self, Read, Write},
    net::{Ipv4Addr, Shutdown},
    sync::{
        mpsc::{channel, Receiver, Sender},
        Arc, Condvar, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

use cantinho_app::{App, Internet, NetState};
use cantinho_cloud::{Blocked, CloudError, Joined, MemberDevice, Tables};
use cantinho_core::id::Id;
use cantinho_lan::{
    conn::{Accept, Conn, Dial},
    LanError, Status,
};
use common::*;
use serde_json::json;

#[derive(Default)]
struct Pipe {
    state: Mutex<(VecDeque<u8>, bool)>,
    changed: Condvar,
}

impl Pipe {
    fn close(&self) {
        self.state.lock().unwrap().1 = true;
        self.changed.notify_all();
    }
}

#[derive(Clone)]
struct End {
    incoming: Arc<Pipe>,
    outgoing: Arc<Pipe>,
    timeout: Arc<Mutex<Option<Duration>>>,
}

fn pair() -> (End, End) {
    let (a, b) = (Arc::new(Pipe::default()), Arc::new(Pipe::default()));
    let end = |incoming: &Arc<Pipe>, outgoing: &Arc<Pipe>| End {
        incoming: incoming.clone(),
        outgoing: outgoing.clone(),
        timeout: Arc::default(),
    };
    (end(&a, &b), end(&b, &a))
}

impl Read for End {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let deadline = self.timeout.lock().unwrap().map(|t| Instant::now() + t);
        let mut state = self.incoming.state.lock().unwrap();
        loop {
            if !state.0.is_empty() {
                let n = buffer.len().min(state.0.len());
                for (slot, byte) in buffer.iter_mut().zip(state.0.drain(..n)) {
                    *slot = byte;
                }
                return Ok(n);
            }
            if state.1 {
                return Ok(0);
            }
            if deadline.is_some_and(|d| Instant::now() >= d) {
                return Err(io::ErrorKind::TimedOut.into());
            }
            let wait = Duration::from_millis(10);
            state = self.incoming.changed.wait_timeout(state, wait).unwrap().0;
        }
    }
}

impl Write for End {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut state = self.outgoing.state.lock().unwrap();
        if state.1 {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        state.0.extend(bytes);
        self.outgoing.changed.notify_all();
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Conn for End {
    fn read_timeout(&self, limit: Option<Duration>) -> io::Result<()> {
        *self.timeout.lock().unwrap() = limit;
        Ok(())
    }
    fn write_timeout(&self, _: Option<Duration>) -> io::Result<()> {
        Ok(())
    }
    fn try_clone(&self) -> io::Result<Box<dyn Conn>> {
        Ok(Box::new(self.clone()))
    }
    fn shutdown(&self, how: Shutdown) {
        if how != Shutdown::Write {
            self.incoming.close();
        }
        self.outgoing.close();
    }
    fn origin(&self) -> String {
        "memoria".into()
    }
}

/// O servidor inteiro: contas, mesas e por onde as conexões passam.
#[derive(Default)]
struct Server {
    devices: BTreeSet<(String, String)>,
    hosts: BTreeMap<String, (String, String)>,
    invites: BTreeMap<String, String>,
    members: BTreeSet<(String, String)>,
    blocked: BTreeSet<(String, String)>,
    listening: BTreeMap<String, Sender<End>>,
    down: bool,
}

type World = Arc<Mutex<Server>>;

#[derive(Clone)]
struct Account(World, &'static str);

impl Tables for Account {
    fn user(&self) -> &str {
        self.1
    }
    fn register_device(&self, key: &str) -> Result<(), CloudError> {
        let row = (self.1.to_string(), key.to_string());
        self.0.lock().unwrap().devices.insert(row);
        Ok(())
    }
    fn open_table(&self, campaign: &str, host_key: &str) -> Result<(), CloudError> {
        let row = (self.1.to_string(), host_key.to_string());
        self.0.lock().unwrap().hosts.insert(campaign.into(), row);
        Ok(())
    }
    fn new_invite(&self, campaign: &str) -> Result<String, CloudError> {
        let mut server = self.0.lock().unwrap();
        let code = format!("CODE{}", server.invites.len());
        server.invites.insert(code.clone(), campaign.into());
        Ok(code)
    }
    fn join_table(&self, code: &str) -> Result<Joined, CloudError> {
        let mut server = self.0.lock().unwrap();
        let campaign = server
            .invites
            .get(code)
            .cloned()
            .ok_or(CloudError::BadInvite)?;
        let row = (campaign.clone(), self.1.to_string());
        if server.blocked.contains(&row) {
            return Err(CloudError::Blocked);
        }
        server.members.insert(row);
        let host_key = server.hosts[&campaign].1.clone();
        Ok(Joined { campaign, host_key })
    }
    fn mine(&self) -> Result<Vec<Joined>, CloudError> {
        let server = self.0.lock().unwrap();
        let mine = server.members.iter().filter(|m| m.1 == self.1);
        Ok(mine
            .map(|m| Joined {
                campaign: m.0.clone(),
                host_key: server.hosts[&m.0].1.clone(),
            })
            .collect())
    }
    fn member_devices(&self, campaign: &str) -> Result<Vec<MemberDevice>, CloudError> {
        let server = self.0.lock().unwrap();
        if server.down {
            return Err(CloudError::Offline);
        }
        let mut all = Vec::new();
        for (_, account) in server.members.iter().filter(|m| m.0 == campaign) {
            for (_, key) in server.devices.iter().filter(|d| &d.0 == account) {
                all.push(MemberDevice {
                    account: account.clone(),
                    key: key.clone(),
                    name: account.clone(),
                });
            }
        }
        Ok(all)
    }
    fn blocked(&self, campaign: &str) -> Result<Vec<Blocked>, CloudError> {
        let server = self.0.lock().unwrap();
        let rows = server.blocked.iter().filter(|b| b.0 == campaign);
        Ok(rows
            .map(|b| Blocked {
                account: b.1.clone(),
                name: b.1.clone(),
            })
            .collect())
    }
    fn remove_member(&self, campaign: &str, account: &str, block: bool) -> Result<(), CloudError> {
        let mut server = self.0.lock().unwrap();
        let row = (campaign.to_string(), account.to_string());
        server.members.remove(&row);
        if block {
            server.blocked.insert(row);
        }
        Ok(())
    }
    fn unblock(&self, campaign: &str, account: &str) -> Result<(), CloudError> {
        let row = (campaign.to_string(), account.to_string());
        self.0.lock().unwrap().blocked.remove(&row);
        Ok(())
    }
}

struct Calls(Receiver<End>);

impl Accept for Calls {
    fn accept(&mut self, wait: Duration) -> Option<Box<dyn Conn>> {
        match self.0.recv_timeout(wait) {
            Ok(end) => Some(Box::new(end)),
            Err(_) => {
                thread::sleep(wait);
                None
            }
        }
    }
}

struct Call(World, String);

impl Dial for Call {
    fn dial(&self, _: Duration) -> Result<Box<dyn Conn>, LanError> {
        let server = self.0.lock().unwrap();
        let (mine, theirs) = pair();
        let master = server.listening.get(&self.1).ok_or(LanError::Io)?;
        master.send(theirs).map_err(|_| LanError::Io)?;
        Ok(Box::new(mine))
    }
}

impl Internet for Account {
    fn tables(&self) -> Result<Box<dyn Tables>, CloudError> {
        Ok(Box::new(self.clone()))
    }
    fn acceptor(&self, campaign: &str) -> Box<dyn Accept> {
        let (sender, receiver) = channel();
        self.0
            .lock()
            .unwrap()
            .listening
            .insert(campaign.into(), sender);
        Box::new(Calls(receiver))
    }
    fn dialer(&self, campaign: &str, _key: &str) -> Arc<dyn Dial> {
        Arc::new(Call(self.0.clone(), campaign.into()))
    }
    fn recheck(&self) -> Duration {
        Duration::from_millis(100)
    }
}

fn account(world: &World, name: &'static str) -> Arc<dyn Internet> {
    Arc::new(Account(world.clone(), name))
}

fn until(what: &str, mut ready: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(15);
    while !ready() {
        assert!(Instant::now() < deadline, "não aconteceu: {what}");
        thread::sleep(Duration::from_millis(20));
    }
}

fn members(app: &mut App, campaign: Id) -> usize {
    let snapshot = state(app, Some(campaign)).snapshot;
    snapshot.and_then(|s| s.view).map_or(0, |v| v.members.len())
}

fn status(app: &mut App) -> Option<Status> {
    match state(app, None).net {
        Some(NetState::Player { status, .. }) => Some(status),
        _ => None,
    }
}

struct Scene {
    world: World,
    gm: App,
    campaign: Id,
    code: String,
    _dir: Dir,
}

fn scene() -> Scene {
    let world = World::default();
    let dir = Dir::new();
    let mut gm = named(&dir, "Mestre");
    let campaign = gm.create_campaign("Mina", "").unwrap();
    let net = account(&world, "gm");
    gm.open_online(&net, campaign).unwrap();
    let code = gm.invite(&net, campaign, false).unwrap();
    Scene {
        world,
        gm,
        campaign,
        code,
        _dir: dir,
    }
}

#[test]
fn invited_account_enters_without_approval() {
    let mut s = scene();
    let dir = Dir::new();
    let mut ana = named(&dir, "Ana");
    ana.join_online(&account(&s.world, "ana"), &s.code).unwrap();
    let campaign = s.campaign;
    until("visão da Ana", || members(&mut ana, campaign) == 2);
    assert_eq!(status(&mut ana), Some(Status::Online { campaign }));
    ana.execute(
        campaign,
        json!({"type": "roll", "spec": {"sides": 20, "quantity": 1, "modifier": 0, "mode": "sum"}}),
    )
    .unwrap();
    until("rolagem no mestre", || {
        let v = state(&mut s.gm, Some(campaign))
            .snapshot
            .unwrap()
            .view
            .unwrap();
        v.rolls.len() == 1
    });
}

#[test]
fn stranger_is_refused() {
    let mut s = scene();
    let dir = Dir::new();
    let mut eve = named(&dir, "Eve");
    // conhece a campanha e a chave do mestre, mas nunca usou um convite
    let key = state(&mut s.gm, None).me.to_string();
    let net = account(&s.world, "eve");
    eve.connect_online(&net, s.campaign, &key).unwrap();
    until("recusa", || status(&mut eve) == Some(Status::Rejected));
    assert_eq!(members(&mut s.gm, s.campaign), 1);
}

#[test]
fn a_wrong_code_says_so() {
    let s = scene();
    let dir = Dir::new();
    let mut ana = named(&dir, "Ana");
    let error = ana.join_online(&account(&s.world, "ana"), "NAOEXISTE");
    assert_eq!(
        serde_json::to_value(error.unwrap_err()).unwrap(),
        json!("bad_invite")
    );
}

#[test]
fn blocked_while_connected_is_cut() {
    let mut s = scene();
    let dir = Dir::new();
    let mut ana = named(&dir, "Ana");
    ana.join_online(&account(&s.world, "ana"), &s.code).unwrap();
    let campaign = s.campaign;
    until("visão da Ana", || members(&mut ana, campaign) == 2);
    let player = state(&mut ana, None).me;
    let net = account(&s.world, "gm");
    s.gm.remove_member(&net, campaign, player, true).unwrap();
    until("Ana fora", || status(&mut ana) == Some(Status::Rejected));
    assert_eq!(members(&mut s.gm, campaign), 1);
    assert_eq!(
        net.tables()
            .unwrap()
            .blocked(&campaign.to_string())
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn removed_on_the_server_is_cut_without_anyone_asking() {
    let mut s = scene();
    let dir = Dir::new();
    let mut ana = named(&dir, "Ana");
    ana.join_online(&account(&s.world, "ana"), &s.code).unwrap();
    let campaign = s.campaign;
    until("visão da Ana", || members(&mut ana, campaign) == 2);
    let tables = account(&s.world, "gm").tables().unwrap();
    tables
        .remove_member(&campaign.to_string(), "ana", true)
        .unwrap();
    until("Ana fora", || status(&mut ana) == Some(Status::Rejected));
    until("Ana fora do núcleo", || members(&mut s.gm, campaign) == 1);
}

#[test]
fn second_device_takes_the_seat_and_the_first_sees_elsewhere() {
    let mut s = scene();
    let (pc_dir, phone_dir) = (Dir::new(), Dir::new());
    let mut pc = named(&pc_dir, "Ana");
    let ana = account(&s.world, "ana");
    pc.join_online(&ana, &s.code).unwrap();
    let campaign = s.campaign;
    until("visão no PC", || members(&mut pc, campaign) == 2);
    let first = state(&mut pc, None).me;
    s.gm.execute(
        campaign,
        json!({"type": "create_character", "id": "0".repeat(32), "owner": first, "name": "Lia", "fields": {}}),
    )
    .unwrap();
    let mut phone = named(&phone_dir, "Ana");
    phone.join_online(&ana, &s.code).unwrap();
    let second = state(&mut phone, None).me;
    until("PC avisado", || status(&mut pc) == Some(Status::Elsewhere));
    until("celular com a ficha", || {
        let snapshot = state(&mut phone, Some(campaign)).snapshot;
        snapshot.and_then(|s| s.view).is_some_and(|v| {
            v.members.contains_key(&second)
                && !v.members.contains_key(&first)
                && serde_json::to_string(&v).unwrap().contains("Lia")
        })
    });
    assert_eq!(members(&mut s.gm, campaign), 2);
}

#[test]
fn someone_elses_key_on_my_account_gains_nothing() {
    let mut s = scene();
    let (ana_dir, bia_dir) = (Dir::new(), Dir::new());
    let mut ana = named(&ana_dir, "Ana");
    ana.join_online(&account(&s.world, "ana"), &s.code).unwrap();
    let campaign = s.campaign;
    until("visão da Ana", || members(&mut ana, campaign) == 2);
    let victim = state(&mut ana, None).me;
    let bia_net = account(&s.world, "bia");
    bia_net
        .tables()
        .unwrap()
        .register_device(&victim.to_string())
        .unwrap();
    let mut bia = named(&bia_dir, "Bia");
    bia.join_online(&bia_net, &s.code).unwrap();
    until("visão da Bia", || members(&mut bia, campaign) == 3);
    thread::sleep(Duration::from_millis(400));
    assert_eq!(status(&mut ana), Some(Status::Online { campaign }));
    let v = state(&mut s.gm, Some(campaign))
        .snapshot
        .unwrap()
        .view
        .unwrap();
    assert!(v.members.contains_key(&victim));
}

#[test]
fn master_back_online_and_the_player_reconnects() {
    let mut s = scene();
    let dir = Dir::new();
    let mut ana = named(&dir, "Ana");
    ana.join_online(&account(&s.world, "ana"), &s.code).unwrap();
    let campaign = s.campaign;
    until("visão da Ana", || members(&mut ana, campaign) == 2);
    s.gm.disconnect();
    until("mestre fora", || status(&mut ana) == Some(Status::Offline));
    s.gm.open_online(&account(&s.world, "gm"), campaign)
        .unwrap();
    until("de volta", || {
        status(&mut ana) == Some(Status::Online { campaign })
    });
}

#[test]
fn a_server_that_does_not_answer_is_not_a_refusal() {
    let mut s = scene();
    let dir = Dir::new();
    let mut ana = named(&dir, "Ana");
    s.world.lock().unwrap().down = true;
    ana.join_online(&account(&s.world, "ana"), &s.code).unwrap();
    thread::sleep(Duration::from_millis(1500));
    assert_ne!(status(&mut ana), Some(Status::Rejected));
    s.world.lock().unwrap().down = false;
    let campaign = s.campaign;
    until("entrou quando o servidor voltou", || {
        members(&mut ana, campaign) == 2
    });
    assert_eq!(members(&mut s.gm, campaign), 2);
}

#[test]
fn a_campaign_is_open_one_way_at_a_time() {
    let mut s = scene();
    let campaign = s.campaign;
    s.gm.open_network(campaign, Ipv4Addr::LOCALHOST).unwrap();
    assert!(matches!(
        state(&mut s.gm, None).net,
        Some(NetState::Master { online: false, .. })
    ));
    s.gm.open_online(&account(&s.world, "gm"), campaign)
        .unwrap();
    assert!(matches!(
        state(&mut s.gm, None).net,
        Some(NetState::Master { online: true, .. })
    ));
}

#[test]
fn a_new_device_sees_the_tables_of_its_account() {
    let s = scene();
    let (pc_dir, phone_dir) = (Dir::new(), Dir::new());
    let mut pc = named(&pc_dir, "Ana");
    let ana = account(&s.world, "ana");
    pc.join_online(&ana, &s.code).unwrap();
    let mut phone = named(&phone_dir, "Ana");
    phone.refresh_tables(&ana).unwrap();
    let listed = state(&mut phone, None).campaigns;
    assert!(listed
        .iter()
        .any(|c| c.summary.campaign == s.campaign && c.online && !c.summary.is_gm));
}
