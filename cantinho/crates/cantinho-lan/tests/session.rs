//! Uma sessão pela rede, de ponta a ponta.

mod common;

use std::net::TcpListener;

use cantinho_core::command::Command;
use cantinho_lan::{LanError, Master, Status};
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
        );
        assert_eq!(got.err(), Some(LanError::Invalid));
    }
}
