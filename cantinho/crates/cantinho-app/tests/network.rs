//! O aplicativo com mestre e jogador pela rede, no mesmo PC.

mod common;

use std::{
    net::{Ipv4Addr, TcpListener},
    thread,
    time::{Duration, Instant},
};

use cantinho_app::{App, Error, NetState};
use cantinho_core::{error::ErrorCode, id::Id};
use cantinho_lan::{code::Code, LanError, Status};
use common::*;
use serde_json::json;

const HERE: Ipv4Addr = Ipv4Addr::LOCALHOST;

fn until(what: &str, mut ready: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(15);
    while !ready() {
        assert!(Instant::now() < deadline, "não aconteceu: {what}");
        thread::sleep(Duration::from_millis(20));
    }
}

fn code_of(gm: &mut App) -> String {
    match state(gm, None).net {
        Some(NetState::Master { code, .. }) => code,
        _ => panic!("a mesa não está aberta"),
    }
}

fn online(player: &mut App, campaign: Id) -> bool {
    matches!(
        state(player, None).net,
        Some(NetState::Player { status: Status::Online { campaign: c }, .. }) if c == campaign
    )
}

fn has_view(app: &mut App, campaign: Id) -> bool {
    state(app, Some(campaign))
        .snapshot
        .is_some_and(|s| s.view.is_some())
}

fn members(app: &mut App, campaign: Id) -> usize {
    state(app, Some(campaign))
        .snapshot
        .unwrap()
        .view
        .unwrap()
        .members
        .len()
}

/// Mestre com a mesa aberta e um jogador já aceito.
fn table(gm_dir: &Dir, player_dir: &Dir) -> (App, App, Id) {
    let mut gm = named(gm_dir, "Lia");
    let mut ana = named(player_dir, "Ana");
    let campaign = gm.create_campaign("Mesa", "").unwrap();
    gm.open_network(campaign, HERE).unwrap();
    ana.join(&code_of(&mut gm)).unwrap();
    let me = state(&mut ana, None).me;
    until(
        "pedido",
        || matches!(state(&mut gm, None).net, Some(NetState::Master { waiting, .. }) if !waiting.is_empty()),
    );
    gm.accept(me).unwrap();
    until("mesa", || {
        online(&mut ana, campaign) && has_view(&mut ana, campaign)
    });
    (gm, ana, campaign)
}

#[test]
fn a_player_joins_is_accepted_and_comes_back() {
    let (a, b) = (Dir::new(), Dir::new());
    let mut gm = named(&a, "Lia");
    let mut ana = named(&b, "Ana");
    let campaign = gm.create_campaign("Mesa", "").unwrap();
    gm.open_network(campaign, HERE).unwrap();
    let code = code_of(&mut gm);
    ana.join(&code).unwrap();
    until(
        "pedido",
        || matches!(state(&mut gm, None).net, Some(NetState::Master { waiting, .. }) if !waiting.is_empty()),
    );
    let Some(NetState::Master { waiting, .. }) = state(&mut gm, None).net else {
        panic!("sem mesa");
    };
    let Some(NetState::Player { number, .. }) = state(&mut ana, None).net else {
        panic!("sem conexão");
    };
    assert_eq!(waiting[0].number, number);
    gm.accept(waiting[0].id).unwrap();
    until("mesa", || {
        online(&mut ana, campaign) && has_view(&mut ana, campaign)
    });
    assert!(state(&mut ana, None).campaigns[0].has_code);

    drop(gm);
    drop(ana);
    let mut gm = a.open();
    let mut ana = b.open();
    gm.open_network(campaign, HERE).unwrap();
    assert_eq!(code_of(&mut gm), code);
    ana.reconnect(campaign).unwrap();
    until("volta sem pedir", || online(&mut ana, campaign));
    gm.execute(
        campaign,
        json!({"type":"rename_campaign","name":"Torre","description":""}),
    )
    .unwrap();
    until("nome novo no jogador", || {
        state(&mut ana, Some(campaign))
            .snapshot
            .unwrap()
            .view
            .unwrap()
            .name
            == "Torre"
    });
}

#[test]
fn a_busy_saved_port_is_reported() {
    let dir = Dir::new();
    let mut gm = named(&dir, "Lia");
    let campaign = gm.create_campaign("Mesa", "").unwrap();
    gm.open_network(campaign, HERE).unwrap();
    let port = Code::parse(&code_of(&mut gm)).unwrap().addr.port();
    gm.disconnect();
    let _taken = TcpListener::bind((HERE, port)).unwrap();
    let saved = std::fs::read(dir.0.join("config.json")).unwrap();
    assert_eq!(
        gm.open_network(campaign, HERE),
        Err(Error::Lan(LanError::Busy))
    );
    assert_eq!(std::fs::read(dir.0.join("config.json")).unwrap(), saved);
}

#[test]
fn reconnect_without_a_code_is_not_found() {
    let dir = Dir::new();
    let mut app = named(&dir, "Lia");
    let campaign = app.create_campaign("Mesa", "").unwrap();
    assert_eq!(
        app.reconnect(campaign),
        Err(Error::Engine(ErrorCode::NotFound))
    );
}

#[test]
fn leaving_online_tells_the_master() {
    let (a, b) = (Dir::new(), Dir::new());
    let (mut gm, mut ana, campaign) = table(&a, &b);
    ana.leave(campaign).unwrap();
    assert!(state(&mut ana, None).campaigns.is_empty());
    assert!(state(&mut ana, None).net.is_none());
    until("saiu no mestre", || members(&mut gm, campaign) == 1);
}

#[test]
fn leaving_offline_forgets_without_hanging() {
    let (a, b) = (Dir::new(), Dir::new());
    let (gm, mut ana, campaign) = table(&a, &b);
    drop(gm);
    until("sem conexão", || !online(&mut ana, campaign));
    let started = Instant::now();
    ana.leave(campaign).unwrap();
    assert!(started.elapsed() < Duration::from_secs(1));
    assert!(state(&mut ana, None).campaigns.is_empty());
}

#[test]
fn only_the_owner_opens_and_only_a_player_leaves() {
    let (a, b) = (Dir::new(), Dir::new());
    let (mut gm, mut ana, campaign) = table(&a, &b);
    assert!(ana.open_network(campaign, HERE).is_err());
    assert_eq!(gm.leave(campaign), Err(Error::Engine(ErrorCode::Forbidden)));
    assert_eq!(
        ana.delete(campaign),
        Err(Error::Engine(ErrorCode::Forbidden))
    );
}

#[test]
fn another_port_may_be_asked_for_when_the_saved_one_is_taken() {
    let dir = Dir::new();
    let mut gm = named(&dir, "Lia");
    let campaign = gm.create_campaign("Mesa", "").unwrap();
    gm.open_network(campaign, HERE).unwrap();
    let port = Code::parse(&code_of(&mut gm)).unwrap().addr.port();
    gm.disconnect();
    let _taken = TcpListener::bind((HERE, port)).unwrap();
    gm.forget_port(campaign).unwrap();
    gm.open_network(campaign, HERE).unwrap();
    assert_ne!(Code::parse(&code_of(&mut gm)).unwrap().addr.port(), port);
}

#[test]
fn a_table_that_fails_to_open_leaves_the_open_one_alone() {
    let dir = Dir::new();
    let mut gm = named(&dir, "Lia");
    let first = gm.create_campaign("Mesa", "").unwrap();
    let second = gm.create_campaign("Outra", "").unwrap();
    gm.open_network(second, HERE).unwrap();
    let port = Code::parse(&code_of(&mut gm)).unwrap().addr.port();
    gm.open_network(first, HERE).unwrap();
    let _taken = TcpListener::bind((HERE, port)).unwrap();
    assert_eq!(
        gm.open_network(second, HERE),
        Err(Error::Lan(LanError::Busy))
    );
    assert!(matches!(
        state(&mut gm, None).net,
        Some(NetState::Master { campaign, .. }) if campaign == first
    ));
    // reabrir a que já está aberta usa a mesma porta
    let code = code_of(&mut gm);
    gm.open_network(first, HERE).unwrap();
    assert_eq!(code_of(&mut gm), code);
}

#[test]
fn a_player_receives_the_map_image() {
    let (a, b) = (Dir::new(), Dir::new());
    let (mut gm, ana, campaign) = table(&a, &b);
    let image = gm.add_image(WEBP, 20, 10).unwrap();
    gm.execute(
        campaign,
        json!({"type":"set_scene","scene":{"image":image}}),
    )
    .unwrap();
    until("imagem no jogador", || {
        ana.image(&image.hash).as_deref() == Some(WEBP)
    });
}

#[test]
fn what_a_player_does_offline_already_shows_on_their_sheet() {
    let (a, b) = (Dir::new(), Dir::new());
    let (mut gm, mut ana, campaign) = table(&a, &b);
    gm.disconnect();
    let sheet = "00000000000000000000000000000001";
    ana.execute(
        campaign,
        json!({"type":"create_character","id":sheet,"owner":null,"name":"Ana","fields":{}}),
    )
    .unwrap();
    ana.execute(
        campaign,
        json!({"type":"update_character","id":sheet,"name":"Nina","fields":{}}),
    )
    .unwrap();
    let snapshot = state(&mut ana, Some(campaign)).snapshot.unwrap();
    assert_eq!(snapshot.pending.len(), 2);
    let view = snapshot.view.unwrap();
    assert_eq!(view.characters.values().next().unwrap().name, "Nina");
}

#[test]
fn a_note_stays_at_home_until_shared() {
    let (a, b) = (Dir::new(), Dir::new());
    let (mut gm, mut ana, campaign) = table(&a, &b);
    let me = state(&mut ana, None).me;
    let seen = |gm: &mut App| {
        let view = state(gm, Some(campaign)).snapshot.unwrap().view.unwrap();
        view.notes.get(&me).cloned()
    };
    ana.save_note(
        campaign,
        json!({"content":"segredo","with_gm":false,"with":[]}),
    )
    .unwrap();
    let mine = state(&mut ana, Some(campaign)).snapshot.unwrap();
    assert_eq!(mine.note.content, "segredo");
    assert!(mine.pending.is_empty());
    ana.save_note(
        campaign,
        json!({"content":"pista","with_gm":true,"with":[]}),
    )
    .unwrap();
    until("nota no mestre", || {
        seen(&mut gm).as_deref() == Some("pista")
    });
    assert_eq!(
        ana.save_note(campaign, json!({"content":1})).unwrap_err(),
        Error::Engine(ErrorCode::Invalid)
    );
}

#[test]
fn state_survives_a_config_write_failure() {
    let (a, b) = (Dir::new(), Dir::new());
    let mut gm = named(&a, "Lia");
    let mut ana = named(&b, "Ana");
    let campaign = gm.create_campaign("Mesa", "").unwrap();
    gm.open_network(campaign, HERE).unwrap();
    // sem poder gravar o código, a tela ainda recebe o estado
    std::fs::remove_file(b.0.join("config.json")).unwrap();
    std::fs::create_dir(b.0.join("config.json")).unwrap();
    ana.join(&code_of(&mut gm)).unwrap();
    let me = state(&mut ana, None).me;
    until(
        "pedido",
        || matches!(state(&mut gm, None).net, Some(NetState::Master { waiting, .. }) if !waiting.is_empty()),
    );
    gm.accept(me).unwrap();
    until("mesa", || {
        matches!(
            ana.state(None).map(|s| s.net),
            Ok(Some(NetState::Player {
                status: Status::Online { .. },
                ..
            }))
        )
    });
}

#[test]
fn a_table_opened_on_loopback_says_only_this_pc_reaches_it() {
    let a = Dir::new();
    let mut gm = named(&a, "Lia");
    let campaign = gm.create_campaign("Mesa", "").unwrap();
    gm.open_network(campaign, HERE).unwrap();
    assert!(matches!(
        state(&mut gm, None).net,
        Some(NetState::Master {
            local_only: true,
            ..
        })
    ));
}
