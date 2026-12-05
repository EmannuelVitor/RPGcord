//! O que alguém mal-intencionado na rede pode tentar.

mod common;

use std::{
    io::{ErrorKind, Read, Write},
    net::{Ipv4Addr, TcpStream},
    time::Duration,
};

use cantinho_core::{
    command::Command,
    protocol::{encode, Body, Envelope},
};
use cantinho_lan::{
    channel::{connect, Receiver, Sender},
    code::Code,
    frame::{Frame, MAX_FRAME},
    identity::Identity,
    is_local, Limits, Status,
};
use common::*;
use serde_json::json;

const WAIT: Duration = Duration::from_secs(5);

fn address(t: &Table) -> Code {
    Code::parse(&t.code()).unwrap()
}

/// Um cliente que fala o canal direto, sem o comportamento do jogador honesto.
fn raw(t: &Table, me: &Identity) -> (Sender, Receiver) {
    let code = address(t);
    let stream = TcpStream::connect(code.addr).unwrap();
    let (sender, receiver, _) = connect(stream, me, "Estranho", code.master, WAIT).unwrap();
    receiver.silence(WAIT).unwrap();
    (sender, receiver)
}

fn closed(receiver: &mut Receiver) -> bool {
    loop {
        match receiver.receive(|| MAX_FRAME) {
            Ok(_) => continue,
            Err(_) => return true,
        }
    }
}

fn plain(t: &Table) -> TcpStream {
    let stream = TcpStream::connect(address(t).addr).unwrap();
    stream.set_read_timeout(Some(WAIT)).unwrap();
    stream
}

/// Fechada pelo outro lado; esgotar o tempo de leitura não conta.
fn ended(mut stream: TcpStream) -> bool {
    let mut buffer = [0; 64];
    match stream.read(&mut buffer) {
        Ok(read) => read == 0,
        Err(error) => !matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut),
    }
}

#[test]
fn only_local_addresses() {
    for ip in [
        "8.8.8.8",
        "100.64.0.1",
        "172.32.0.1",
        "192.169.0.1",
        "0.0.0.0",
    ] {
        assert!(!is_local(ip.parse::<Ipv4Addr>().unwrap()), "{ip}");
    }
    for ip in [
        "127.0.0.1",
        "10.1.2.3",
        "172.16.0.1",
        "192.168.0.9",
        "169.254.7.7",
    ] {
        assert!(is_local(ip.parse::<Ipv4Addr>().unwrap()), "{ip}");
    }
}

#[test]
fn a_silent_connection_is_dropped_and_others_play() {
    let t = Table::with(Limits {
        handshake: Duration::from_millis(200),
        ..limits()
    });
    let silent = plain(&t);
    let ana = t.seat("Ana");
    assert!(ended(silent));
    ana.run(t.campaign, d20());
    until("rolagem", || {
        view(&t.host, t.campaign).unwrap().rolls.len() == 1
    });
}

#[test]
fn connections_over_the_cap_are_closed() {
    let t = Table::with(Limits {
        connections: 2,
        ..limits()
    });
    let _held = (plain(&t), plain(&t));
    std::thread::sleep(Duration::from_millis(100));
    assert!(ended(plain(&t)));
}

#[test]
fn the_ninth_waiting_player_is_turned_away() {
    let t = Table::with(Limits {
        per_address: 32,
        ..limits()
    });
    let mut held = Vec::new();
    for _ in 0..8 {
        held.push(raw(&t, &Identity::temporary()));
    }
    until("oito aguardando", || t.master().waiting().len() == 8);
    let (_tx, mut rx) = raw(&t, &Identity::temporary());
    assert!(closed(&mut rx));
    assert_eq!(t.master().waiting().len(), 8);
}

#[test]
fn a_waiting_player_may_not_talk_to_the_engine() {
    let t = Table::new();
    for frame in [
        Frame::Engine(vec![1; 10]),
        Frame::Engine(vec![1; 5000]),
        Frame::Rejected,
    ] {
        let (mut tx, mut rx) = raw(&t, &Identity::temporary());
        let _ = tx.send(&frame);
        assert!(closed(&mut rx));
        until("fila vazia", || t.master().waiting().is_empty());
    }
}

#[test]
fn waiting_expires() {
    let t = Table::with(Limits {
        waiting: Duration::from_millis(200),
        ..limits()
    });
    let (_tx, mut rx) = raw(&t, &Identity::temporary());
    assert!(closed(&mut rx));
    until("fila vazia", || t.master().waiting().is_empty());
}

#[test]
fn a_second_connection_replaces_the_first() {
    let t = Table::new();
    let me = Identity::temporary();
    let (_tx1, mut first) = raw(&t, &me);
    until("aguardando", || t.master().waiting().len() == 1);
    let (_tx2, _second) = raw(&t, &me);
    assert!(closed(&mut first));
    assert_eq!(t.master().waiting().len(), 1);
}

#[test]
fn engine_garbage_from_a_member_ends_only_that_connection() {
    let t = Table::new();
    let ana = t.seat("Ana");
    let me = Identity::temporary();
    let (mut tx, mut rx) = raw(&t, &me);
    until("aguardando", || t.master().waiting().len() == 1);
    t.master().accept(me.id()).unwrap();
    tx.send(&Frame::Engine(b"lixo".to_vec())).unwrap();
    assert!(closed(&mut rx));
    ana.run(t.campaign, d20());
    until("rolagem", || {
        view(&t.host, t.campaign).unwrap().rolls.len() == 1
    });
}

#[test]
fn random_bytes_never_take_the_master_down() {
    let t = Table::new();
    let mut seed = 7u64;
    for _ in 0..200 {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let junk: Vec<u8> = (0..(seed % 200))
            .map(|i| (seed >> (i % 56)) as u8)
            .collect();
        if let Ok(mut stream) = TcpStream::connect(address(&t).addr) {
            let _ = stream.write_all(&junk);
        }
    }
    let ana = t.seat("Ana");
    ana.wait_for(Status::Online {
        campaign: t.campaign,
    });
}

/// Um membro que fala o canal direto.
fn raw_member(t: &Table, me: &Identity) -> (Sender, Receiver) {
    let channel = raw(t, me);
    until("aguardando", || !t.master().waiting().is_empty());
    t.master().accept(me.id()).unwrap();
    channel
}

#[test]
fn a_member_that_does_not_read_is_not_served_further() {
    let t = Table::with(Limits {
        backlog: 1 << 20,
        ..limits()
    });
    let me = Identity::temporary();
    let (mut tx, mut rx) = raw_member(&t, &me);
    let mut bytes = b"RIFF\0\0\0\0WEBP".to_vec();
    bytes.resize(200_000, 7);
    let image = t
        .host
        .lock()
        .unwrap()
        .add_image(&bytes, 4096, 4096)
        .unwrap();
    let scene = serde_json::from_value(json!({ "image": image })).unwrap();
    t.run(Command::SetScene { scene });
    let ask = |body| Frame::Engine(encode(&Envelope::new(t.campaign, body)));
    for _ in 0..150 {
        tx.send(&ask(Body::Hello { revision: 0 })).unwrap();
        tx.send(&ask(Body::WantImage {
            hash: image.hash.clone(),
        }))
        .unwrap();
    }
    tx.send(&Frame::Engine(b"lixo".to_vec())).unwrap();
    // o lixo só encerra quando for lido, e o mestre não lê mais nada enquanto a saída está cheia
    std::thread::sleep(Duration::from_secs(4));
    assert!(t.master().connected().contains(&me.id()));
    // quem volta a ler recebe tudo e o mestre segue de onde parou
    assert!(closed(&mut rx));
    until("saiu", || t.master().connected().is_empty());
}

#[test]
fn one_address_may_only_knock_a_few_times() {
    let t = Table::with(Limits {
        per_address: 2,
        ..limits()
    });
    let _held = (plain(&t), raw(&t, &Identity::temporary()));
    until("aguardando", || t.master().waiting().len() == 1);
    assert!(ended(plain(&t)));
}

#[test]
fn members_do_not_count_against_their_address() {
    let t = Table::with(Limits {
        per_address: 1,
        ..limits()
    });
    let _ana = t.seat("Ana");
    let _beto = t.seat("Beto");
    assert_eq!(t.master().connected().len(), 2);
}

#[test]
fn a_removed_member_cannot_keep_the_connection() {
    let t = Table::new();
    let me = Identity::temporary();
    let (mut tx, mut rx) = raw_member(&t, &me);
    t.run(Command::RemoveMember { player: me.id() });
    assert!(closed(&mut rx));
    until("conexão encerrada", || tx.send(&Frame::Ping).is_err());
}
