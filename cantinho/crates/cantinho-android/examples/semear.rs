//! Dados de teste para o app Android, sem pôr nada de depuração nele:
//! `cargo run -p cantinho-android --example semear -- <pasta vazia>`
//! e depois copie o conteúdo da pasta para o `filesDir` do app (`adb push` + `run-as`).
//!
//! A pasta fica com duas campanhas: uma em que o aparelho é o mestre e outra em que é jogador
//! (recebida pela rede local, como numa mesa de verdade).

use std::{
    net::Ipv4Addr,
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};

use cantinho_app::{App, NetState};
use cantinho_core::{
    id::{Id, PlayerId},
    map::ImageRef,
};
use image_webp::{ColorType, WebPEncoder};
use serde_json::{json, Value};

fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("diga a pasta"));
    let master = tempfile::tempdir().unwrap();
    let mut device = named(out, "Ana");
    let mut gm = named(master.path().to_path_buf(), "Lia");

    // o aparelho como mestre: névoa translúcida e o pino oculto à vista
    let mine = device.create_campaign("Minha mesa", "").unwrap();
    let ana = device.state(None).unwrap().me;
    table(&mut device, mine, ana);

    // o aparelho como jogador: só o que o mestre deixa ver
    let campaign = gm.create_campaign("Mesa da Lia", "").unwrap();
    gm.open_network(campaign, Ipv4Addr::LOCALHOST).unwrap();
    let Some(NetState::Master { code, .. }) = gm.state(None).unwrap().net else {
        panic!("a mesa não abriu");
    };
    device.join(&code).unwrap();
    until("o pedido", || match gm.state(None).unwrap().net {
        Some(NetState::Master { waiting, .. }) => !waiting.is_empty(),
        _ => false,
    });
    gm.accept(ana).unwrap();
    let hashes = table(&mut gm, campaign, ana);
    until("as imagens", || {
        device.state(Some(campaign)).unwrap();
        hashes.iter().all(|hash| device.image(hash).is_some())
    });
    println!("pronto");
}

fn named(dir: PathBuf, name: &str) -> App {
    let mut app = App::open(dir, cantinho_lan::silent()).unwrap();
    app.set_name(name).unwrap();
    app
}

fn until(what: &str, mut ready: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(15);
    while !ready() {
        assert!(Instant::now() < deadline, "não aconteceu: {what}");
        thread::sleep(Duration::from_millis(20));
    }
}

/// Uma imagem em xadrez de duas cores.
fn picture(app: &mut App, width: u16, height: u16, cell: usize, colors: [[u8; 3]; 2]) -> ImageRef {
    let pixels: Vec<u8> = (0..usize::from(height))
        .flat_map(|y| (0..usize::from(width)).flat_map(move |x| colors[(x / cell + y / cell) % 2]))
        .collect();
    let mut bytes = Vec::new();
    WebPEncoder::new(&mut bytes)
        .encode(&pixels, width.into(), height.into(), ColorType::Rgb8)
        .unwrap();
    app.add_image(&bytes, width, height).unwrap()
}

/// Cena com mapa, névoa, luz, cenários e pinos; `player` ganha um herói. Devolve as imagens
/// que um jogador precisa receber.
fn table(app: &mut App, campaign: Id, player: PlayerId) -> Vec<String> {
    let map = picture(app, 1200, 900, 150, [[96, 140, 90], [150, 130, 90]]);
    let wolf = picture(app, 64, 64, 16, [[40, 40, 40], [220, 220, 220]]);
    let chest = picture(app, 80, 40, 20, [[200, 40, 40], [240, 200, 40]]);
    let id = |n: u8| format!("{n:032x}");
    let mut run = |command: Value| app.execute(campaign, command).unwrap();
    run(json!({ "type": "set_scene", "scene": {
        "name": "Clareira", "image": map, "grid": true, "fog": true, "vision": "individual",
        "revealed": [{ "x": 85, "y": 20, "radius": 9 }],
        "lights": [{ "id": id(9), "name": "Fogueira", "x": 70, "y": 70, "bright": 6, "dim": 16,
                     "intensity": 0.9, "color": "#ff8030", "enabled": true }],
    }}));
    for (n, owner, name) in [(1, Some(player), "Bia"), (2, None, "Caio")] {
        run(
            json!({ "type": "create_character", "id": id(n), "owner": owner, "name": name, "fields": {} }),
        );
    }
    let mut token = |n: u8, x: u8, y: u8, color: &str, hidden: bool, kind: Value| {
        run(json!({ "type": "save_token", "token":
            { "id": id(n), "x": x, "y": y, "color": color, "hidden": hidden, "kind": kind } }));
    };
    token(
        3,
        25,
        40,
        "#3070d0",
        false,
        json!({ "hero": { "character": id(1) } }),
    );
    token(
        4,
        40,
        80,
        "#30a060",
        false,
        json!({ "hero": { "character": id(2) } }),
    );
    token(
        5,
        72,
        66,
        "#b75252",
        false,
        json!({ "monster": { "name": "Lobo", "image": wolf } }),
    );
    token(
        6,
        30,
        32,
        "#8b73d8",
        true,
        json!({ "monster": { "name": "Emboscada" } }),
    );
    for (n, name, x, y, image, fog_affected) in [
        (7, "Baú", 82, 22, Some(&chest), true),
        (8, "Placa", 55, 12, None, false),
    ] {
        run(
            json!({ "type": "save_asset", "asset": { "id": id(n), "name": name, "image": image,
            "x": x, "y": y, "width": 12, "rotation": 15, "fog_affected": fog_affected } }),
        );
    }
    [map, wolf, chest]
        .into_iter()
        .map(|image| image.hash)
        .collect()
}
