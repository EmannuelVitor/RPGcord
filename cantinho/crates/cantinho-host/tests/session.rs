use std::{
    collections::BTreeMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};

use cantinho_core::{
    command::Command,
    dice::{RollMode, RollSpec},
    env::Entropy,
    error::ErrorCode,
    id::{Id, PlayerId},
    sheet::FieldValue,
};
use cantinho_host::{Clock, Host, OsEntropy, SystemClock};
use cantinho_store::{FileStore, MemoryStore, Storage, StoreError};
use serde_json::json;

/// Armazenamento que sobrevive ao host e pode ser mandado falhar.
#[derive(Clone, Default)]
struct Shared {
    inner: Arc<Mutex<MemoryStore>>,
    failing: Arc<AtomicBool>,
}

impl Storage for Shared {
    fn load(&self, key: &str) -> Result<Option<Vec<u8>>, StoreError> {
        self.inner.lock().unwrap().load(key)
    }
    fn save(&mut self, key: &str, bytes: &[u8]) -> Result<(), StoreError> {
        if self.failing.load(Ordering::SeqCst) {
            return Err(StoreError::Io);
        }
        self.inner.lock().unwrap().save(key, bytes)
    }
    fn remove(&mut self, key: &str) -> Result<(), StoreError> {
        self.inner.lock().unwrap().remove(key)
    }
    fn keys(&self) -> Result<Vec<String>, StoreError> {
        self.inner.lock().unwrap().keys()
    }
}

type TestHost = Host<Shared, SystemClock, OsEntropy>;

const GM: u8 = 1;
const A: u8 = 2;
const B: u8 = 3;

fn who(n: u8) -> PlayerId {
    PlayerId::from_bytes([n; 32])
}

fn open(n: u8, store: &Shared) -> TestHost {
    Host::open(who(n), store.clone(), SystemClock, OsEntropy).unwrap()
}

struct Table {
    hosts: BTreeMap<PlayerId, TestHost>,
    stores: BTreeMap<PlayerId, Shared>,
    offline: Vec<PlayerId>,
    campaign: Id,
}

impl Table {
    fn new() -> Table {
        let stores: BTreeMap<_, _> = [GM, A, B].map(|n| (who(n), Shared::default())).into();
        let mut hosts: BTreeMap<_, _> = [GM, A, B]
            .map(|n| (who(n), open(n, &stores[&who(n)])))
            .into();
        let gm = hosts.get_mut(&who(GM)).unwrap();
        let campaign = gm.create_campaign("Mestre", "Mesa", "").unwrap();
        for (n, name) in [(A, "Ana"), (B, "Beto")] {
            let add = Command::AddMember {
                player: who(n),
                name: name.into(),
            };
            gm.execute(campaign, add).unwrap();
        }
        let mut table = Table {
            hosts,
            stores,
            offline: Vec::new(),
            campaign,
        };
        for n in [A, B] {
            table.host(n).join_campaign(campaign, who(GM)).unwrap();
            table.connect(n);
        }
        table
    }

    fn host(&mut self, n: u8) -> &mut TestHost {
        self.hosts.get_mut(&who(n)).unwrap()
    }

    fn run(&mut self, n: u8, command: Command) -> Id {
        let campaign = self.campaign;
        let id = self.host(n).execute(campaign, command).unwrap();
        self.pump();
        id
    }

    fn connect(&mut self, n: u8) {
        self.offline.retain(|p| *p != who(n));
        self.host(n).peer_connected(who(GM)).unwrap();
        self.pump();
    }

    /// Entrega o que está nas caixas de saída; o que envolve quem está fora do ar se perde.
    fn pump(&mut self) {
        loop {
            let mut queue = Vec::new();
            for (&from, host) in &mut self.hosts {
                queue.extend(host.take_outbox().into_iter().map(|o| (from, o)));
            }
            if queue.is_empty() {
                return;
            }
            for (from, message) in queue {
                if !self.offline.contains(&from) && !self.offline.contains(&message.to) {
                    let to = self.hosts.get_mut(&message.to).unwrap();
                    // quem ainda não entrou na campanha ignora o que chega dela
                    let got = to.receive(from, &message.bytes);
                    assert!(matches!(got, Ok(()) | Err(ErrorCode::NotFound)), "{got:?}");
                }
            }
        }
    }

    fn create(&mut self, n: u8) -> Id {
        let id = self.host(n).new_id();
        self.run(
            n,
            Command::CreateCharacter {
                id,
                owner: None,
                name: "p".into(),
                fields: BTreeMap::new(),
            },
        );
        id
    }
}

fn edit(id: Id, field: &str, value: u32) -> Command {
    Command::UpdateCharacter {
        id,
        name: None,
        fields: BTreeMap::from([(field.to_string(), json!(value))]),
    }
}

fn d20() -> Command {
    Command::Roll {
        spec: RollSpec {
            sides: 20,
            quantity: 1,
            modifier: 0,
            mode: RollMode::Sum,
        },
    }
}

#[test]
fn full_session_gm_and_two_players() {
    let mut t = Table::new();
    let campaign = t.campaign;
    t.run(
        GM,
        Command::ApplyPreset {
            preset: "dnd-5e".into(),
        },
    );
    let ana = t.create(A);
    t.run(A, d20());
    let beto = t.create(B);
    assert_ne!(ana, beto);

    t.offline.push(who(B));
    t.run(B, edit(beto, "dnd-level", 3));
    t.run(B, d20());
    assert_eq!(t.host(B).snapshot(campaign).unwrap().pending.len(), 2);
    t.run(GM, edit(beto, "dnd-xp", 900));
    t.connect(B);

    let gm = t.host(GM).snapshot(campaign).unwrap().view.unwrap();
    assert_eq!(gm.rolls.len(), 2);
    assert_eq!(
        gm.characters[&beto].fields["dnd-level"],
        FieldValue::Number(3.0)
    );
    assert_eq!(
        gm.characters[&beto].fields["dnd-xp"],
        FieldValue::Number(900.0)
    );
    for n in [A, B] {
        let snapshot = t.host(n).snapshot(campaign).unwrap();
        let view = snapshot.view.unwrap();
        assert!(snapshot.pending.is_empty());
        assert_eq!(
            (view.revision, &view.characters, &view.rolls),
            (gm.revision, &gm.characters, &gm.rolls)
        );
    }
}

#[test]
fn reopen_restores_authority_and_replica() {
    let dir = std::env::temp_dir().join(format!("cantinho-host-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let open = |n: u8| {
        let store = FileStore::open(dir.join(n.to_string())).unwrap();
        Host::open(who(n), store, SystemClock, OsEntropy).unwrap()
    };
    let (mut gm, mut a) = (open(GM), open(A));
    let campaign = gm.create_campaign("Mestre", "Mesa", "").unwrap();
    gm.execute(
        campaign,
        Command::AddMember {
            player: who(A),
            name: "Ana".into(),
        },
    )
    .unwrap();
    a.join_campaign(campaign, who(GM)).unwrap();
    a.execute(campaign, d20()).unwrap();
    let before = (gm.snapshot(campaign), a.snapshot(campaign));
    drop((gm, a));
    let (gm, a) = (open(GM), open(A));
    assert_eq!((gm.snapshot(campaign), a.snapshot(campaign)), before);
    assert!(gm.campaigns()[0].is_gm && !a.campaigns()[0].is_gm);
    assert_eq!(a.snapshot(campaign).unwrap().pending.len(), 1);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn storage_failure_changes_nothing_and_sends_nothing() {
    let mut t = Table::new();
    let campaign = t.campaign;
    t.host(A).execute(campaign, d20()).unwrap();
    let from_a = t.host(A).take_outbox().remove(0);

    for n in [GM, A] {
        t.stores[&who(n)].failing.store(true, Ordering::SeqCst);
        let before = t.host(n).snapshot(campaign);
        t.host(n).take_events();
        assert_eq!(t.host(n).execute(campaign, d20()), Err(ErrorCode::Storage));
        if n == GM {
            assert_eq!(
                t.host(n).receive(who(A), &from_a.bytes),
                Err(ErrorCode::Storage)
            );
        }
        assert_eq!(t.host(n).snapshot(campaign), before);
        assert!(t.host(n).take_outbox().is_empty());
        assert!(t.host(n).take_events().is_empty());
    }
}

#[test]
fn damaged_file_is_reported_and_preserved() {
    let mut store = Shared::default();
    let mut gm = open(GM, &store);
    let broken = gm.create_campaign("Mestre", "Quebrada", "").unwrap();
    let fine = gm.create_campaign("Mestre", "Inteira", "").unwrap();
    let bytes = store.load(&broken.to_string()).unwrap().unwrap();
    let half = &bytes[..bytes.len() / 2];
    store.save(&broken.to_string(), half).unwrap();

    let mut gm = open(GM, &store);
    let damaged: Vec<_> = gm.campaigns().into_iter().filter(|c| c.damaged).collect();
    assert_eq!((damaged.len(), damaged[0].campaign), (1, broken));
    assert_eq!(gm.execute(broken, d20()), Err(ErrorCode::Storage));
    assert_eq!(gm.join_campaign(broken, who(A)), Err(ErrorCode::Invalid));
    assert!(gm.snapshot(broken).is_none());
    assert!(gm.execute(fine, d20()).is_ok());
    assert_eq!(store.load(&broken.to_string()).unwrap().unwrap(), half);
}

#[test]
fn file_of_another_identity_is_not_adopted() {
    let store = Shared::default();
    open(GM, &store)
        .create_campaign("Mestre", "Mesa", "")
        .unwrap();
    assert!(open(A, &store).campaigns()[0].damaged);
}

#[test]
fn joining_while_connected_brings_the_table() {
    let (mut gm, mut a) = (open(GM, &Shared::default()), open(A, &Shared::default()));
    let campaign = gm.create_campaign("Mestre", "Mesa", "").unwrap();
    let add = Command::AddMember {
        player: who(A),
        name: "Ana".into(),
    };
    gm.execute(campaign, add).unwrap();
    gm.take_outbox(); // chegou antes de A entrar na campanha, e se perdeu
    a.join_campaign(campaign, who(GM)).unwrap();
    for message in a.take_outbox() {
        gm.receive(who(A), &message.bytes).unwrap();
    }
    for message in gm.take_outbox() {
        a.receive(who(GM), &message.bytes).unwrap();
    }
    assert!(a.snapshot(campaign).unwrap().view.is_some());
}

#[test]
fn removed_player_loses_shared_view() {
    let mut t = Table::new();
    let campaign = t.campaign;
    assert!(t.host(B).snapshot(campaign).unwrap().view.is_some());
    t.run(GM, Command::RemoveMember { player: who(B) });
    assert!(t.host(B).snapshot(campaign).unwrap().view.is_none());
}

#[test]
fn join_forget_and_unknown_campaigns() {
    let mut t = Table::new();
    let campaign = t.campaign;
    assert_eq!(
        t.host(A).join_campaign(campaign, who(GM)),
        Err(ErrorCode::Invalid)
    );
    let other = t.host(A).new_id();
    assert_eq!(
        t.host(A).join_campaign(other, who(A)),
        Err(ErrorCode::Invalid)
    );
    assert_eq!(t.host(A).execute(other, d20()), Err(ErrorCode::NotFound));
    t.host(A).forget_campaign(campaign).unwrap();
    assert!(t.host(A).campaigns().is_empty());
    assert!(t.stores[&who(A)].keys().unwrap().is_empty());
    assert_eq!(
        t.host(A).forget_campaign(campaign),
        Err(ErrorCode::NotFound)
    );
    let message = cantinho_core::protocol::encode(&cantinho_core::protocol::Envelope::new(
        other,
        cantinho_core::protocol::Body::Hello { revision: 0 },
    ));
    assert_eq!(
        t.host(A).receive(who(GM), &message),
        Err(ErrorCode::NotFound)
    );
    assert_eq!(t.host(A).receive(who(GM), b"x"), Err(ErrorCode::Protocol));
}

#[test]
fn system_clock_and_entropy_work() {
    assert!(SystemClock.now_ms() > 1_700_000_000_000);
    let mut buf = [0; 32];
    OsEntropy.fill(&mut buf);
    assert_ne!(buf, [0; 32]);
}

fn note_of(t: &mut Table, viewer: u8, author: u8) -> Option<String> {
    let campaign = t.campaign;
    let view = t.host(viewer).snapshot(campaign).unwrap().view.unwrap();
    view.notes.get(&who(author)).cloned()
}

fn write_note(t: &mut Table, n: u8, text: &str, with_gm: bool, with: &[u8]) {
    let campaign = t.campaign;
    let with = with.iter().map(|&p| who(p)).collect();
    t.host(n).save_note(campaign, text, with_gm, with).unwrap();
}

#[test]
fn unshared_note_never_leaves_the_device() {
    let mut t = Table::new();
    let campaign = t.campaign;
    write_note(&mut t, A, "SEGREDO", false, &[]);
    assert!(t.host(A).take_outbox().is_empty());
    assert!(t.host(A).snapshot(campaign).unwrap().pending.is_empty());
    assert_eq!(
        t.host(A).snapshot(campaign).unwrap().note.content,
        "SEGREDO"
    );
}

#[test]
fn shared_note_reaches_only_who_it_was_shared_with() {
    let mut t = Table::new();
    write_note(&mut t, A, "para o Beto", false, &[B]);
    t.pump();
    assert_eq!(note_of(&mut t, B, A).as_deref(), Some("para o Beto"));
    assert_eq!(note_of(&mut t, GM, A), None);
    write_note(&mut t, A, "para o mestre", true, &[]);
    t.pump();
    assert_eq!(note_of(&mut t, B, A), None);
    assert_eq!(note_of(&mut t, GM, A).as_deref(), Some("para o mestre"));
    write_note(&mut t, GM, "do mestre", false, &[A]);
    t.pump();
    assert_eq!(note_of(&mut t, A, GM).as_deref(), Some("do mestre"));
    assert_eq!(note_of(&mut t, B, GM), None);
}

#[test]
fn retracting_offline_drops_the_queued_text_and_beats_a_late_copy() {
    let mut t = Table::new();
    t.offline.push(who(A));
    write_note(&mut t, A, "VAZOU", true, &[B]);
    let late = t.host(A).take_outbox();
    write_note(&mut t, A, "guardei", false, &[]);
    let campaign = t.campaign;
    let pending = t.host(A).snapshot(campaign).unwrap().pending;
    assert_eq!(pending.len(), 1);
    assert!(!format!("{pending:?}").contains("VAZOU"));
    t.pump();
    t.connect(A);
    assert_eq!(note_of(&mut t, B, A), None);
    // a publicação antiga chega depois do recolhimento
    for message in late {
        t.host(GM).receive(who(A), &message.bytes).unwrap();
    }
    t.pump();
    assert_eq!(note_of(&mut t, B, A), None);
    assert_eq!(note_of(&mut t, GM, A), None);
}

#[test]
fn publish_note_is_not_a_screen_command() {
    let mut t = Table::new();
    let campaign = t.campaign;
    let command = Command::PublishNote {
        seq: 1,
        content: "x".into(),
        with_gm: true,
        with: Default::default(),
    };
    assert_eq!(
        t.host(A).execute(campaign, command),
        Err(ErrorCode::Invalid)
    );
}

#[test]
fn secrets_stay_in_the_gm_snapshot() {
    let mut t = Table::new();
    let campaign = t.campaign;
    let id = t.host(GM).new_id();
    let npc = serde_json::from_value(json!({"id": id, "name": "Ferreiro"})).unwrap();
    t.run(GM, Command::SaveNpc { npc });
    assert_eq!(
        t.host(GM)
            .snapshot(campaign)
            .unwrap()
            .secrets
            .unwrap()
            .npcs
            .len(),
        1
    );
    assert!(t.host(A).snapshot(campaign).unwrap().secrets.is_none());
}

#[test]
fn backup_restores_on_a_new_device_and_players_converge() {
    let mut t = Table::new();
    let campaign = t.campaign;
    t.run(
        GM,
        Command::SetJournal {
            content: "dia 1".into(),
        },
    );
    write_note(&mut t, GM, "NOTA-DO-MESTRE", false, &[]);
    write_note(&mut t, A, "NOTA-DA-ANA", true, &[]);
    t.pump();
    let backup = t.host(GM).export_backup(campaign).unwrap();
    assert!(!String::from_utf8_lossy(&backup).contains("NOTA-DA-ANA"));
    assert_eq!(t.host(A).export_backup(campaign), Err(ErrorCode::Forbidden));
    for _ in 0..5 {
        t.run(A, d20());
    }

    // aparelho novo, mesma identidade
    let store = Shared::default();
    t.hosts.insert(who(GM), open(GM, &store));
    assert_eq!(t.host(GM).restore_backup(&backup, false), Ok(campaign));
    t.pump();
    let gm = t.host(GM).snapshot(campaign).unwrap();
    assert_eq!(gm.note.content, "NOTA-DO-MESTRE");
    let gm = gm.view.unwrap();
    for n in [A, B] {
        let view = t.host(n).snapshot(campaign).unwrap().view.unwrap();
        assert_eq!(
            (view.revision, &view.journal, view.rolls.len()),
            (gm.revision, &gm.journal, 0)
        );
    }
    t.run(A, d20());
    assert_eq!(
        t.host(GM)
            .snapshot(campaign)
            .unwrap()
            .view
            .unwrap()
            .rolls
            .len(),
        1
    );
}

#[test]
fn restore_over_existing_needs_permission_and_keeps_current_shared_notes() {
    let mut t = Table::new();
    let campaign = t.campaign;
    write_note(&mut t, A, "compartilhada", true, &[]);
    t.pump();
    let backup = t.host(GM).export_backup(campaign).unwrap();
    write_note(&mut t, A, "", false, &[]);
    t.pump();
    assert_eq!(
        t.host(GM).restore_backup(&backup, false),
        Err(ErrorCode::Invalid)
    );
    t.host(GM).restore_backup(&backup, true).unwrap();
    t.pump();
    // o que a Ana recolheu não volta
    assert_eq!(note_of(&mut t, GM, A), None);
}

#[test]
fn tampered_or_foreign_backups_are_refused() {
    let mut t = Table::new();
    let campaign = t.campaign;
    let backup = t.host(GM).export_backup(campaign).unwrap();
    assert_eq!(
        t.host(A).restore_backup(&backup, true),
        Err(ErrorCode::Forbidden)
    );
    assert_eq!(
        t.host(GM).restore_backup(b"{}", true),
        Err(ErrorCode::Protocol)
    );
    let mut raw: serde_json::Value = serde_json::from_slice(&backup).unwrap();
    raw["data"]["state"]["members"] = json!({});
    let bytes = serde_json::to_vec(&raw).unwrap();
    assert_eq!(
        t.host(GM).restore_backup(&bytes, true),
        Err(ErrorCode::Invalid)
    );
}

#[test]
fn absurd_numbers_in_a_backup_or_a_note_do_not_panic() {
    let mut t = Table::new();
    let campaign = t.campaign;
    let backup = t.host(GM).export_backup(campaign).unwrap();
    let mut raw: serde_json::Value = serde_json::from_slice(&backup).unwrap();
    raw["data"]["state"]["revision"] = json!(u64::MAX);
    let bytes = serde_json::to_vec(&raw).unwrap();
    assert_eq!(
        t.host(GM).restore_backup(&bytes, true),
        Err(ErrorCode::Invalid)
    );

    let command = Command::PublishNote {
        seq: u64::MAX,
        content: "x".into(),
        with_gm: true,
        with: Default::default(),
    };
    let message = cantinho_core::protocol::encode(&cantinho_core::protocol::Envelope::new(
        campaign,
        cantinho_core::protocol::Body::Command {
            id: t.host(A).new_id(),
            command,
        },
    ));
    t.host(GM).receive(who(A), &message).unwrap();
    t.pump();
    write_note(&mut t, A, "depois", true, &[]);
}

/// Como `pump`, mas desiste em vez de girar para sempre.
fn pump_bounded(t: &mut Table) {
    for _ in 0..200 {
        let mut queue = Vec::new();
        for (&from, host) in &mut t.hosts {
            queue.extend(host.take_outbox().into_iter().map(|o| (from, o)));
        }
        if queue.is_empty() {
            return;
        }
        for (from, message) in queue {
            if !t.offline.contains(&from) && !t.offline.contains(&message.to) {
                let _ = t
                    .hosts
                    .get_mut(&message.to)
                    .unwrap()
                    .receive(from, &message.bytes);
            }
        }
    }
    panic!("as mensagens não param");
}

#[test]
fn note_edit_after_a_lost_removal_does_not_loop() {
    let mut t = Table::new();
    write_note(&mut t, A, "um", true, &[]);
    t.pump();
    t.offline.push(who(A));
    t.run(GM, Command::RemoveMember { player: who(A) });
    t.offline.clear();
    write_note(&mut t, A, "dois", true, &[]);
    pump_bounded(&mut t);
}

#[test]
fn shared_note_comes_back_after_removal_and_re_adding() {
    let mut t = Table::new();
    write_note(&mut t, A, "para o Beto", false, &[B]);
    t.pump();
    for gone in [A, B] {
        t.run(GM, Command::RemoveMember { player: who(gone) });
        t.run(
            GM,
            Command::AddMember {
                player: who(gone),
                name: "de volta".into(),
            },
        );
        t.connect(gone);
        t.connect(A);
        assert_eq!(
            note_of(&mut t, B, A).as_deref(),
            Some("para o Beto"),
            "{gone}"
        );
    }
}

#[test]
fn players_notes_come_back_after_restoring_on_a_new_device() {
    let mut t = Table::new();
    let campaign = t.campaign;
    write_note(&mut t, A, "da Ana", true, &[]);
    t.pump();
    let backup = t.host(GM).export_backup(campaign).unwrap();
    t.hosts.insert(who(GM), open(GM, &Shared::default()));
    t.host(GM).restore_backup(&backup, false).unwrap();
    t.pump();
    assert_eq!(note_of(&mut t, GM, A).as_deref(), Some("da Ana"));
}

#[test]
fn a_full_queue_never_blocks_taking_a_note_back() {
    let mut t = Table::new();
    let campaign = t.campaign;
    write_note(&mut t, A, "segredo", true, &[]);
    t.pump();
    t.offline.push(who(A));
    for _ in 0..200 {
        t.run(A, d20());
    }
    write_note(&mut t, A, "guardada", false, &[]);
    assert_eq!(
        t.host(A).snapshot(campaign).unwrap().note.content,
        "guardada"
    );
    t.pump();
    t.connect(A);
    assert_eq!(note_of(&mut t, GM, A), None);
}

#[test]
fn players_catch_up_with_a_master_whose_revision_went_back() {
    let mut t = Table::new();
    let campaign = t.campaign;
    let mut raw: serde_json::Value =
        serde_json::from_slice(&t.host(GM).export_backup(campaign).unwrap()).unwrap();
    raw["data"]["state"]["revision"] = json!(9_000_000_000_000u64);
    let future = serde_json::to_vec(&raw).unwrap();
    t.host(GM).restore_backup(&future, true).unwrap();
    t.pump();
    // outro aparelho, sem a campanha, e uma cópia mais antiga: a revisão volta atrás
    raw["data"]["state"]["revision"] = json!(5);
    let old = serde_json::to_vec(&raw).unwrap();
    t.hosts.insert(who(GM), open(GM, &Shared::default()));
    t.host(GM).restore_backup(&old, false).unwrap();
    t.pump();
    t.run(
        GM,
        Command::SetJournal {
            content: "depois".into(),
        },
    );
    t.connect(A);
    let view = t.host(A).snapshot(campaign).unwrap().view.unwrap();
    assert_eq!(view.journal, "depois");
    t.run(GM, Command::RemoveMember { player: who(A) });
    assert!(t.host(A).snapshot(campaign).unwrap().view.is_none());
}

#[test]
fn a_tampered_backup_is_cleaned_before_it_is_adopted() {
    let mut t = Table::new();
    let campaign = t.campaign;
    let mut raw: serde_json::Value =
        serde_json::from_slice(&t.host(GM).export_backup(campaign).unwrap()).unwrap();
    raw["data"]["state"]["journal"] = json!("a".repeat(5_000_000));
    raw["data"]["state"]["initiative"] = json!({"entries":[{"id":"0".repeat(32),"token":null,"name":"x","value":1}],
        "active":"0".repeat(32),"round":u32::MAX,"running":true});
    let bytes = serde_json::to_vec(&raw).unwrap();
    t.host(GM).restore_backup(&bytes, true).unwrap();
    t.pump();
    t.run(GM, Command::AdvanceInitiative { forward: true });
    let view = t.host(A).snapshot(campaign).unwrap().view.unwrap();
    assert_eq!(
        (view.journal.len(), view.initiative.round <= 9999),
        (20_000, true)
    );
}

#[test]
fn the_map_survives_a_restore_on_a_new_device() {
    let mut t = Table::new();
    let campaign = t.campaign;
    let hero = t.create(A);
    let token = t.host(A).new_id();
    t.run(
        A,
        Command::SaveToken {
            token: serde_json::from_value(
                json!({"id": token, "x": 4, "y": 5, "kind": {"hero": {"character": hero}}}),
            )
            .unwrap(),
        },
    );
    t.run(
        GM,
        Command::SetScene {
            scene: serde_json::from_value(json!({"fog": true, "name": "Caverna"})).unwrap(),
        },
    );
    let before = t.host(B).snapshot(campaign).unwrap().view.unwrap();
    let backup = t.host(GM).export_backup(campaign).unwrap();
    t.hosts.insert(who(GM), open(GM, &Shared::default()));
    t.host(GM).restore_backup(&backup, false).unwrap();
    t.pump();
    let after = t.host(B).snapshot(campaign).unwrap().view.unwrap();
    assert_eq!((after.scene, after.tokens), (before.scene, before.tokens));
}
