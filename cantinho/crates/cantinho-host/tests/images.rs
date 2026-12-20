//! Imagens: entrada, entrega a quem pode ver e conferência pelo conteúdo.

use std::collections::BTreeMap;

use cantinho_core::{
    command::Command,
    error::ErrorCode,
    id::{Id, PlayerId},
    map::ImageRef,
    protocol::{decode, encode, Body, Envelope, Outbound},
};
use cantinho_host::{Host, OsEntropy, SystemClock, MAX_IMAGE_BYTES};
use cantinho_store::MemoryStore;
use serde_json::json;

type Device = Host<MemoryStore, SystemClock, OsEntropy>;

fn who(n: u8) -> PlayerId {
    PlayerId::from_bytes([n; 32])
}

fn webp(fill: u8, size: usize) -> Vec<u8> {
    let mut bytes = b"RIFF\0\0\0\0WEBP".to_vec();
    bytes.resize(size.max(12), fill);
    bytes
}

struct Table {
    gm: Device,
    ana: Device,
    campaign: Id,
}

impl Table {
    fn new() -> Table {
        let open = |n| Host::open(who(n), MemoryStore::default(), SystemClock, OsEntropy).unwrap();
        let (mut gm, mut ana): (Device, Device) = (open(1), open(2));
        let campaign = gm.create_campaign("Mestre", "Mesa", "").unwrap();
        gm.execute(
            campaign,
            Command::AddMember {
                player: who(2),
                name: "Ana".into(),
            },
        )
        .unwrap();
        gm.take_outbox();
        ana.join_campaign(campaign, who(1)).unwrap();
        let mut table = Table { gm, ana, campaign };
        table.pump();
        table
    }

    /// Entrega tudo e devolve quantas vezes cada imagem foi pedida.
    fn pump(&mut self) -> BTreeMap<String, usize> {
        let mut asked = BTreeMap::new();
        loop {
            let (to_ana, to_gm): (Vec<Outbound>, Vec<Outbound>) =
                (self.gm.take_outbox(), self.ana.take_outbox());
            if to_ana.is_empty() && to_gm.is_empty() {
                return asked;
            }
            for m in to_gm {
                if let Body::WantImage { hash } = decode(&m.bytes).unwrap().body {
                    *asked.entry(hash).or_insert(0) += 1;
                }
                self.gm.receive(who(2), &m.bytes).unwrap();
            }
            for m in to_ana {
                self.ana.receive(who(1), &m.bytes).unwrap();
            }
        }
    }

    fn show(&mut self, image: &ImageRef) {
        let scene = serde_json::from_value(json!({ "image": image })).unwrap();
        self.gm
            .execute(self.campaign, Command::SetScene { scene })
            .unwrap();
    }

    fn message(&self, body: Body) -> Vec<u8> {
        encode(&Envelope::new(self.campaign, body))
    }
}

#[test]
fn only_small_webp_images_come_in() {
    let mut t = Table::new();
    let image = t.gm.add_image(&webp(1, 100), 800, 600).unwrap();
    assert_eq!(
        (image.hash.len(), image.width, image.height),
        (64, 800, 600)
    );
    assert_eq!(t.gm.image(&image.hash), Some(webp(1, 100)));
    assert_eq!(
        t.gm.add_image(b"\x89PNG........", 8, 8),
        Err(ErrorCode::Invalid)
    );
    assert_eq!(
        t.gm.add_image(&webp(1, 100), 5000, 8),
        Err(ErrorCode::Invalid)
    );
    assert_eq!(t.gm.add_image(&webp(1, 100), 0, 8), Err(ErrorCode::Invalid));
    assert_eq!(
        t.gm.add_image(&webp(1, MAX_IMAGE_BYTES + 1), 8, 8),
        Err(ErrorCode::Full)
    );
    assert!(t.gm.add_image(&webp(1, MAX_IMAGE_BYTES), 8, 8).is_ok());
}

#[test]
fn a_player_receives_what_they_see_and_asks_only_once() {
    let mut t = Table::new();
    let image =
        t.gm.add_image(&webp(2, MAX_IMAGE_BYTES), 4096, 4096)
            .unwrap();
    t.show(&image);
    assert_eq!(t.pump()[&image.hash], 1);
    assert_eq!(t.ana.image(&image.hash), t.gm.image(&image.hash));
    t.show(&image);
    assert!(t.pump().is_empty());
}

#[test]
fn a_hidden_image_is_neither_asked_for_nor_handed_out() {
    let mut t = Table::new();
    let image = t.gm.add_image(&webp(3, 50), 8, 8).unwrap();
    let asset = serde_json::from_value(json!({"id": t.gm.new_id(), "name": "baú", "image": &image,
        "x": 1, "y": 1, "width": 10, "hidden": true}))
    .unwrap();
    t.gm.execute(t.campaign, Command::SaveAsset { asset })
        .unwrap();
    assert!(t.pump().is_empty());
    let want = t.message(Body::WantImage {
        hash: image.hash.clone(),
    });
    t.gm.receive(who(2), &want).unwrap();
    t.gm.receive(who(9), &want).unwrap();
    assert!(t.gm.take_outbox().is_empty());
}

#[test]
fn wrong_or_unwanted_bytes_are_refused() {
    let mut t = Table::new();
    let image = t.gm.add_image(&webp(4, 50), 8, 8).unwrap();
    let unwanted = t.message(Body::Image {
        hash: image.hash.clone(),
        data: webp(4, 50),
    });
    assert_eq!(t.ana.receive(who(1), &unwanted), Err(ErrorCode::Protocol));
    t.show(&image);
    t.gm.take_outbox()
        .into_iter()
        .for_each(|m| t.ana.receive(who(1), &m.bytes).unwrap());
    let forged = t.message(Body::Image {
        hash: image.hash.clone(),
        data: webp(5, 50),
    });
    assert_eq!(t.ana.receive(who(1), &forged), Err(ErrorCode::Protocol));
    assert_eq!(t.ana.receive(who(9), &forged), Err(ErrorCode::Forbidden));
    assert_eq!(t.ana.image(&image.hash), None);
}

#[test]
fn a_lost_image_is_asked_again_after_reconnecting() {
    let mut t = Table::new();
    let image = t.gm.add_image(&webp(6, 50), 8, 8).unwrap();
    t.show(&image);
    t.gm.take_outbox()
        .into_iter()
        .for_each(|m| t.ana.receive(who(1), &m.bytes).unwrap());
    assert_eq!(t.ana.take_outbox().len(), 1); // o pedido se perde
    t.ana.peer_connected(who(1)).unwrap();
    assert_eq!(t.pump()[&image.hash], 1);
    assert!(t.ana.image(&image.hash).is_some());
}

fn deliver(from: &mut Device, to: &mut Device, who_from: u8) {
    for m in from.take_outbox() {
        let _ = to.receive(who(who_from), &m.bytes);
    }
}

#[test]
fn an_image_that_left_the_view_in_transit_is_not_lost() {
    for arrives_late in [true, false] {
        let mut t = Table::new();
        let image = t.gm.add_image(&webp(7, 50), 8, 8).unwrap();
        t.show(&image);
        deliver(&mut t.gm, &mut t.ana, 1);
        if arrives_late {
            deliver(&mut t.ana, &mut t.gm, 2); // o mestre já respondeu
        }
        let late = t.gm.take_outbox();
        let request = t.ana.take_outbox();
        let empty = Command::SetScene {
            scene: Default::default(),
        };
        t.gm.execute(t.campaign, empty).unwrap();
        deliver(&mut t.gm, &mut t.ana, 1);
        for m in request {
            t.gm.receive(who(2), &m.bytes).unwrap(); // chega quando já não é visível
        }
        for m in late {
            t.ana.receive(who(1), &m.bytes).unwrap();
        }
        t.show(&image);
        t.pump();
        assert!(t.ana.image(&image.hash).is_some(), "{arrives_late}");
    }
}

#[test]
fn the_same_image_is_handed_out_once_until_the_player_reconnects() {
    let mut t = Table::new();
    let image = t.gm.add_image(&webp(8, 50), 8, 8).unwrap();
    t.show(&image);
    t.pump();
    let want = t.message(Body::WantImage {
        hash: image.hash.clone(),
    });
    for _ in 0..20 {
        t.gm.receive(who(2), &want).unwrap();
    }
    assert!(t.gm.take_outbox().is_empty());
    let hello = t.message(Body::Hello { revision: 0 });
    t.gm.receive(who(2), &hello).unwrap();
    t.gm.take_outbox();
    t.gm.receive(who(2), &want).unwrap();
    assert_eq!(t.gm.take_outbox().len(), 1);
}

#[test]
fn a_picture_a_player_says_reaches_the_master() {
    let mut t = Table::new();
    let image = t.ana.add_image(&webp(9, 50), 8, 8).unwrap();
    let say = Command::Say {
        text: String::new(),
        to: None,
        image: Some(image.clone()),
        spoiler: false,
    };
    t.ana.execute(t.campaign, say).unwrap();
    t.pump();
    assert_eq!(t.gm.image(&image.hash), Some(webp(9, 50)));
}

#[test]
fn a_player_cannot_push_a_picture_that_is_too_big_or_forged() {
    let mut t = Table::new();
    let image = t.gm.add_image(&webp(10, 50), 8, 8).unwrap();
    let forged = t.message(Body::Image {
        hash: image.hash.clone(),
        data: webp(11, 50),
    });
    assert_eq!(t.gm.receive(who(2), &forged), Err(ErrorCode::Protocol));
    let huge = webp(12, MAX_IMAGE_BYTES + 1);
    let big = t.message(Body::Image {
        hash: "0".repeat(64),
        data: huge,
    });
    assert_eq!(t.gm.receive(who(2), &big), Err(ErrorCode::Protocol));
    let stranger = t.message(Body::Image {
        hash: image.hash.clone(),
        data: webp(10, 50),
    });
    assert_eq!(t.gm.receive(who(9), &stranger), Err(ErrorCode::Forbidden));
}
