//! O que os exemplos dividem: um aparelho com nome e uma cena de teste.

use std::path::PathBuf;

use cantinho_app::App;
use cantinho_core::{
    id::{Id, PlayerId},
    map::ImageRef,
};
use image_webp::{ColorType, WebPEncoder};
use serde_json::{json, Value};

pub fn named(dir: PathBuf, name: &str) -> App {
    let mut app = App::open(dir, cantinho_lan::silent()).unwrap();
    app.set_name(name).unwrap();
    app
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
pub fn table(app: &mut App, campaign: Id, player: PlayerId) -> Vec<String> {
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
    run(json!({ "type": "set_journal", "content":
        "Sessão 1: o grupo chegou à Clareira.

Um lobo ronda a fogueira, e o baú continua fechado." }));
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
        json!({ "monster": { "name": "Lobo", "image": wolf, "revealed": ["health", "attribute:f"],
            "sheet": { "level": 3, "hp": 8, "maxHp": 12,
                "attributes": [{ "id": "f", "label": "Força", "value": "14" },
                               { "id": "s", "label": "Segredo", "value": "OCULTO" }] } } }),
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
    let entry = |n: u8, token: u8, name: &str, value: u8| json!({ "id": id(n), "token": id(token), "name": name, "value": value });
    run(
        json!({ "type": "set_initiative", "initiative": { "round": 1, "running": true, "active": id(11),
        "entries": [entry(10, 6, "Emboscada", 18), entry(11, 5, "Lobo", 14), entry(12, 3, "Bia", 11)] } }),
    );
    [map, wolf, chest]
        .into_iter()
        .map(|image| image.hash)
        .collect()
}
