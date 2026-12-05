//! Uma sessão pela rede, de ponta a ponta.

mod common;

use std::{
    net::TcpListener,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    time::Duration,
};

use cantinho_core::command::Command;
use cantinho_lan::{silent, LanError, Limits, Master, Notify, Status};
use common::*;
use serde_json::json;

#[test]
fn join_wait_accept_and_play() {
    let t = Table::new();
    let ana = t.knock("Ana");
    ana.wait_for(Status::Waiting);
    let waiting = t.master().waiting();
    assert_eq!(
        (
            waiting.len(),
            waiting[0].name.as_str(),
            waiting[0].number.len()
        ),
        (1, "Ana", 9)
    );
    t.master().accept(ana.identity.id()).unwrap();
    ana.wait_for(Status::Online {
        campaign: t.campaign,
    });
    until("sincronizar", || view(&ana.host, t.campaign).is_some());
    ana.run(t.campaign, d20());
    ana.host
        .lock()
        .unwrap()
        .save_note(t.campaign, "oi mestre", true, Default::default())
        .unwrap();
    ana.player.flush();
    until("rolagem e nota no mestre", || {
        let v = view(&t.host, t.campaign).unwrap();
        v.rolls.len() == 1 && v.notes.len() == 1
    });
    t.run(Command::SetJournal {
        content: "dia 1".into(),
    });
    until("diário no jogador", || {
        view(&ana.host, t.campaign).unwrap().journal == "dia 1"
    });
    assert_eq!(t.master().connected(), [ana.identity.id()]);
}

#[test]
fn nothing_reaches_the_engine_before_acceptance() {
    let t = Table::new();
    let before = view(&t.host, t.campaign).unwrap();
    let ana = t.knock("Ana");
    t.run(Command::SetJournal {
        content: "segredo".into(),
    });
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert_eq!(view(&t.host, t.campaign).unwrap().members, before.members);
    assert!(ana.host.lock().unwrap().campaigns().is_empty());
}

#[test]
fn rejected_player_stops_trying() {
    let t = Table::new();
    let ana = t.knock("Ana");
    t.master().reject(ana.identity.id()).unwrap();
    ana.wait_for(Status::Rejected);
    std::thread::sleep(std::time::Duration::from_millis(400));
    assert!(t.master().waiting().is_empty());
}

#[test]
fn a_3_mb_scene_image_arrives() {
    let t = Table::new();
    let ana = t.seat("Ana");
    let mut bytes = b"RIFF\0\0\0\0WEBP".to_vec();
    bytes.resize(cantinho_host::MAX_IMAGE_BYTES, 7);
    let image = t
        .host
        .lock()
        .unwrap()
        .add_image(&bytes, 4096, 4096)
        .unwrap();
    let scene = serde_json::from_value(json!({ "image": image })).unwrap();
    t.run(Command::SetScene { scene });
    until("imagem", || {
        ana.host.lock().unwrap().image(&image.hash) == Some(bytes.clone())
    });
}

#[test]
fn the_player_survives_a_master_restart_on_the_same_port() {
    let mut t = Table::new();
    let ana = t.seat("Ana");
    let code = t.code();
    t.master = None;
    ana.wait_for(Status::Offline);
    ana.run(t.campaign, d20());
    assert!(view(&ana.host, t.campaign).is_some());
    let port = cantinho_lan::code::Code::parse(&code).unwrap().addr.port();
    let master = Master::open_with(
        t.host.clone(),
        t.identity.clone(),
        t.campaign,
        "Mestre",
        local(port),
        limits(),
        silent(),
    )
    .unwrap();
    t.master = Some(master);
    assert_eq!(t.code(), code);
    // quem já é membro entra sem pedir de novo
    until("rolagem feita com o mestre fora", || {
        view(&t.host, t.campaign).unwrap().rolls.len() == 1
    });
    assert!(t.master().waiting().is_empty());
}

#[test]
fn a_removed_player_is_disconnected_and_loses_the_view() {
    let t = Table::new();
    let ana = t.seat("Ana");
    t.run(Command::RemoveMember {
        player: ana.identity.id(),
    });
    ana.wait_for(Status::Rejected);
    assert!(view(&ana.host, t.campaign).is_none());
    until("desconexão", || t.master().connected().is_empty());
}

#[test]
fn a_busy_port_is_reported() {
    let t = Table::new();
    let taken = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = taken.local_addr().unwrap().port();
    let got = Master::open_with(
        t.host.clone(),
        t.identity.clone(),
        t.campaign,
        "Mestre",
        local(port),
        limits(),
        silent(),
    );
    assert_eq!(got.err(), Some(LanError::Busy));
}

#[test]
fn only_the_campaign_owner_opens_it_and_only_good_codes_join() {
    let t = Table::new();
    let ana = t.seat("Ana");
    let got = Master::open_with(
        ana.host.clone(),
        ana.identity.clone(),
        t.campaign,
        "Ana",
        local(0),
        limits(),
        silent(),
    );
    assert_eq!(got.err(), Some(LanError::Invalid));
    let public = cantinho_lan::code::Code {
        addr: "8.8.8.8:80".parse().unwrap(),
        master: [0; 10],
    };
    for code in ["abc".to_string(), public.encode()] {
        let got = cantinho_lan::Player::join_with(
            ana.host.clone(),
            ana.identity.clone(),
            "Ana",
            &code,
            limits(),
            silent(),
        );
        assert_eq!(got.err(), Some(LanError::Invalid));
    }
}

/// Um aviso que só conta, e o contador.
fn counting() -> (Notify, Arc<AtomicUsize>) {
    let count = Arc::new(AtomicUsize::new(0));
    let seen = count.clone();
    let notify: Notify = Arc::new(move || {
        seen.fetch_add(1, Ordering::SeqCst);
    });
    (notify, count)
}

/// Roda a ação e espera os dois lados pararem de avisar antes de voltar.
fn rises(what: &str, counter: &AtomicUsize, act: impl FnOnce()) {
    std::thread::sleep(Duration::from_millis(200));
    let before = counter.load(Ordering::SeqCst);
    act();
    until(what, || counter.load(Ordering::SeqCst) > before);
}

#[test]
fn the_screen_is_told_when_the_table_changes() {
    let (gm_notice, gm) = counting();
    let (guest_notice, guest) = counting();
    let t = Table::notifying(gm_notice);
    let mut ana = None;
    rises("pedido no mestre", &gm, || {
        ana = Some(Seat::notifying("Ana", &t.code(), guest_notice));
    });
    let ana = ana.unwrap();
    ana.wait_for(Status::Waiting);
    rises("aceitação no jogador", &guest, || {
        t.master().accept(ana.identity.id()).unwrap();
    });
    until("sincronizar", || view(&ana.host, t.campaign).is_some());
    rises("rolagem no mestre", &gm, || ana.run(t.campaign, d20()));
    rises("rolagem no jogador", &guest, || t.run(d20()));
    rises("saída no mestre", &gm, move || drop(ana));
}

#[test]
fn a_refusal_and_an_expiry_are_told() {
    let (notice, gm) = counting();
    let t = Table::with_notice(
        Limits {
            waiting: Duration::from_millis(600),
            ..limits()
        },
        notice,
    );
    let ana = t.knock("Ana");
    rises("recusa", &gm, || {
        t.master().reject(ana.identity.id()).unwrap()
    });
    let _beto = t.knock("Beto");
    rises("expiração", &gm, || {});
}

#[test]
fn a_notice_may_read_the_host() {
    let t = Table::new();
    let identity = Arc::new(cantinho_lan::identity::Identity::temporary());
    let host = device(&identity);
    let reader = host.clone();
    let notice: Notify = Arc::new(move || {
        let _ = reader.lock().unwrap().campaigns();
    });
    let player = cantinho_lan::Player::join_with(
        host.clone(),
        identity.clone(),
        "Ana",
        &t.code(),
        limits(),
        notice,
    )
    .unwrap();
    until("pedido", || !t.master().waiting().is_empty());
    t.master().accept(identity.id()).unwrap();
    until("sincronizar", || view(&host, t.campaign).is_some());
    t.run(d20());
    until("rolagem", || {
        view(&host, t.campaign).unwrap().rolls.len() == 1
    });
    drop(player);
}

#[test]
fn closing_a_player_does_not_wait_for_the_network() {
    // alguém que aceita a conexão e nunca responde ao aperto de mão
    let silent_server = TcpListener::bind("127.0.0.1:0").unwrap();
    let code = cantinho_lan::code::Code {
        addr: local(silent_server.local_addr().unwrap().port()),
        master: [0; 10],
    }
    .encode();
    let seat = Seat::new("Ana", &code);
    let _held = silent_server.accept().unwrap();
    let started = std::time::Instant::now();
    drop(seat.player);
    assert!(started.elapsed() < Duration::from_secs(1));
}
