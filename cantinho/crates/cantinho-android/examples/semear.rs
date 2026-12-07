//! Dados de teste para o app Android, sem pôr nada de depuração nele:
//! `cargo run -p cantinho-android --example semear -- <pasta vazia>`
//! e depois copie o conteúdo da pasta para o `filesDir` do app (`adb push` + `run-as`).
//!
//! A pasta fica com duas campanhas: uma em que o aparelho é o mestre e outra em que é jogador
//! (recebida pela rede local, como numa mesa de verdade).

mod comum;

use std::{
    net::Ipv4Addr,
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};

use cantinho_app::NetState;
use comum::{named, table};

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

fn until(what: &str, mut ready: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(15);
    while !ready() {
        assert!(Instant::now() < deadline, "não aconteceu: {what}");
        thread::sleep(Duration::from_millis(20));
    }
}
