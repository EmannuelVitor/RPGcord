//! O outro lado da mesa, no PC, para testar o app Android no emulador. Comandos pela entrada.
//!
//! O PC é o mestre (o emulador o alcança em 10.0.2.2); comandos: aceitar, recusar, remover, estado.
//! `cargo run -p cantinho-android --example mesa -- mestre <pasta vazia>`
//!
//! O emulador é o mestre; antes, `adb forward tcp:<porta> tcp:<porta>` (a porta sai no começo).
//! Comandos: estado, sair.
//! `cargo run -p cantinho-android --example mesa -- jogador <pasta vazia> <código do emulador>`

mod comum;

use std::{
    io::BufRead,
    net::{Ipv4Addr, SocketAddrV4},
    path::PathBuf,
};

use cantinho_app::{App, NetState};
use cantinho_core::id::Id;
use cantinho_lan::code::Code;
use comum::{named, table};

/// O mesmo código, apontando para outro endereço.
fn redirect(code: &str, ip: Ipv4Addr) -> (String, u16) {
    let mut code = Code::parse(code).expect("código");
    code.addr = SocketAddrV4::new(ip, code.addr.port());
    (code.encode(), code.addr.port())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["mestre", dir] => master(named(PathBuf::from(dir), "Lia")),
        ["jogador", dir, code] => player(named(PathBuf::from(dir), "Beto"), code),
        _ => panic!("use: mestre <pasta> | jogador <pasta> <código>"),
    }
}

fn lines() -> impl Iterator<Item = String> {
    std::io::stdin().lock().lines().map_while(Result::ok)
}

fn master(mut gm: App) {
    let campaign = gm.create_campaign("Mesa do PC", "").unwrap();
    gm.open_network(campaign, Ipv4Addr::LOCALHOST).unwrap();
    let Some(NetState::Master { code, .. }) = gm.state(None).unwrap().net else {
        panic!("a mesa não abriu");
    };
    let emulator = redirect(&code, Ipv4Addr::new(10, 0, 2, 2)).0;
    println!("código: {emulator}");
    let mut scene = false;
    for line in lines() {
        let Some(NetState::Master {
            waiting, connected, ..
        }) = gm.state(None).unwrap().net
        else {
            panic!("a mesa fechou");
        };
        match (line.trim(), waiting.first()) {
            ("aceitar", Some(who)) => {
                gm.accept(who.id).unwrap();
                if !scene {
                    table(&mut gm, campaign, who.id);
                    scene = true;
                }
                println!("aceito: {} {}", who.name, who.number);
            }
            ("recusar", Some(who)) => {
                gm.reject(who.id).unwrap();
                println!("recusado: {}", who.name);
            }
            ("remover", _) => remove_players(&mut gm, campaign),
            _ => {
                let names: Vec<_> = waiting.iter().map(|w| (&w.name, &w.number)).collect();
                println!("aguardando: {names:?} conectados: {}", connected.len());
                print_view(&mut gm, campaign);
            }
        }
    }
}

fn remove_players(gm: &mut App, campaign: Id) {
    let view = gm.state(Some(campaign)).unwrap().snapshot.unwrap().view;
    let view = view.unwrap();
    for player in view.members.keys().filter(|&&id| id != view.gm) {
        let command = serde_json::json!({ "type": "remove_member", "player": player });
        gm.execute(campaign, command).unwrap();
        println!("removido");
    }
}

fn player(mut app: App, code: &str) {
    let (code, port) = redirect(code, Ipv4Addr::LOCALHOST);
    println!("porta: {port}");
    app.join(&code).unwrap();
    for line in lines() {
        let state = app.state(None).unwrap();
        let Some(NetState::Player {
            campaign,
            status,
            number,
            ..
        }) = state.net
        else {
            println!("sem conexão");
            continue;
        };
        println!("número: {number} estado: {status:?}");
        if let Some(campaign) = campaign {
            if line.trim() == "sair" {
                app.leave(campaign).unwrap();
                println!("saiu");
            } else {
                print_view(&mut app, campaign);
            }
        }
    }
}

/// Quantos estão na mesa e onde estão os pinos.
fn print_view(app: &mut App, campaign: Id) {
    let snapshot = app.state(Some(campaign)).unwrap().snapshot;
    let Some(view) = snapshot.and_then(|s| s.view) else {
        println!("sem visão");
        return;
    };
    let tokens = serde_json::to_value(&view.tokens).unwrap();
    let places: Vec<String> = tokens
        .as_object()
        .into_iter()
        .flatten()
        .map(|(id, token)| format!("{}:({},{})", &id[31..], token["x"], token["y"]))
        .collect();
    println!(
        "mesa '{}' membros: {} pinos: {places:?}",
        view.name,
        view.members.len()
    );
}
