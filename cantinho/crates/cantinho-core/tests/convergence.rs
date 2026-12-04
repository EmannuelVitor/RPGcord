//! Um mestre e dois jogadores numa rede que perde, repete e troca a ordem das mensagens.

use std::collections::{BTreeMap, VecDeque};

use cantinho_core::{
    authority::Authority,
    command::Command,
    dice::{RollMode, RollSpec},
    env::{Entropy, Env},
    id::{Id, PlayerId},
    note::Note,
    protocol::Outbound,
    replica::Replica,
    state::State,
    view::view_for,
};
use serde_json::json;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

impl Entropy for Rng {
    fn fill(&mut self, buf: &mut [u8]) {
        for byte in buf {
            *byte = (self.next() >> 24) as u8;
        }
    }
}

fn gm() -> PlayerId {
    PlayerId::from_bytes([1; 32])
}

struct Message {
    from: PlayerId,
    to: PlayerId,
    bytes: Vec<u8>,
}

struct World {
    authority: Authority,
    players: BTreeMap<PlayerId, Replica>,
    network: VecDeque<Message>,
    entropy: Rng,
    issued: u64,
}

impl World {
    fn post(&mut self, from: PlayerId, outbound: Vec<Outbound>) {
        self.network.extend(outbound.into_iter().map(|o| Message {
            from,
            to: o.to,
            bytes: o.bytes,
        }));
    }

    fn deliver(&mut self, message: Message) {
        if message.to == gm() {
            let mut env = Env {
                now_ms: self.issued,
                entropy: &mut self.entropy,
            };
            let t = self
                .authority
                .receive(message.from, &message.bytes, &mut env)
                .unwrap();
            self.authority = t.next;
            self.post(gm(), t.outbound);
        } else {
            let t = self.players[&message.to]
                .receive(message.from, &message.bytes)
                .unwrap();
            self.players.insert(message.to, t.next);
            self.post(message.to, t.outbound);
        }
    }

    fn connect(&mut self, player: PlayerId) {
        let t = self.players[&player].connected(gm());
        self.players.insert(player, t.next);
        self.post(player, t.outbound);
    }

    fn command_id(&mut self) -> Id {
        self.issued += 1;
        Id::parse(&format!("{:032x}", self.issued)).unwrap()
    }

    fn random_note(&mut self, rng: &mut Rng, id: Id, player: PlayerId) {
        let other = PlayerId::from_bytes(
            [if player.to_string().starts_with("Ag") {
                3
            } else {
                2
            }; 32],
        );
        let note = Note {
            content: format!("nota {}", self.issued),
            with_gm: rng.below(3) == 0,
            with: (rng.below(2) == 0).then_some(other).into_iter().collect(),
        };
        if let Ok(t) = self.players[&player].save_note(id, note, self.issued) {
            self.players.insert(player, t.next);
            self.post(player, t.outbound);
        }
    }

    fn random_map_command(&mut self, rng: &mut Rng, player: PlayerId) -> Command {
        let token = Id::parse(&format!("{:032x}", 700 + rng.below(4))).unwrap();
        let character = Id::parse(&format!("{:032x}", 500 + rng.below(3))).unwrap();
        fn value<T: serde::de::DeserializeOwned>(json: serde_json::Value) -> T {
            serde_json::from_value(json).unwrap()
        }
        match rng.below(5) {
            0 => Command::SetScene {
                scene: value(
                    json!({"excluded": if rng.below(2) == 0 { vec![player] } else { vec![] }}),
                ),
            },
            1 => Command::SaveToken {
                token: value(
                    json!({"id": token, "x": 1, "y": 1, "hidden": rng.below(2) == 0,
                    "kind": {"monster": {"name": "m"}}}),
                ),
            },
            2 => Command::SaveToken {
                token: value(json!({"id": token, "x": 1, "y": 1,
                    "kind": {"hero": {"character": character}}})),
            },
            3 => Command::MoveToken {
                id: token,
                x: rng.below(100) as f64,
                y: 5.0,
            },
            _ => Command::DeleteToken { id: token },
        }
    }

    fn random_command(&mut self, rng: &mut Rng) {
        let id = self.command_id();
        let players: Vec<PlayerId> = self.players.keys().copied().collect();
        let player = players[rng.below(players.len())];
        let character = Id::parse(&format!("{:032x}", 500 + rng.below(3))).unwrap();
        let from_gm = rng.below(4) == 0;
        if !from_gm && rng.below(3) == 0 {
            self.random_note(rng, id, player);
            return;
        }
        let command = match rng.below(if from_gm { 9 } else { 5 }) {
            _ if rng.below(3) == 0 => self.random_map_command(rng, player),
            0 => Command::Roll {
                // o modificador marca cada rolagem enviada
                spec: RollSpec {
                    sides: 20,
                    quantity: 1,
                    modifier: self.issued as i32,
                    mode: RollMode::Sum,
                },
            },
            1 => Command::CreateCharacter {
                id: character,
                owner: None,
                name: "p".into(),
                fields: BTreeMap::new(),
            },
            2 => Command::UpdateCharacter {
                id: character,
                name: Some(format!("n{}", self.issued)),
                fields: BTreeMap::from([("legacy-level".to_string(), json!(rng.below(99)))]),
            },
            3 => Command::LinkCharacter {
                player,
                character: Some(character),
            },
            4 => Command::DeleteCharacter { id: character },
            5 => Command::RemoveMember { player },
            6 => Command::SetJournal {
                content: format!("dia {}", self.issued),
            },
            7 => Command::AdvanceInitiative { forward: true },
            _ => Command::AddMember {
                player,
                name: "de volta".into(),
            },
        };
        if from_gm {
            let mut env = Env {
                now_ms: self.issued,
                entropy: &mut self.entropy,
            };
            if let Ok(t) = self.authority.local(id, &command, &mut env) {
                self.authority = t.next;
                self.post(gm(), t.outbound);
            }
        } else if let Ok(t) = self.players[&player].local(id, command) {
            self.players.insert(player, t.next);
            self.post(player, t.outbound);
        }
    }
}

#[test]
fn players_converge_to_the_gm_view() {
    for seed in 1..=600u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let campaign = Id::parse(&format!("{:032x}", 7)).unwrap();
        let mut state = State::new(campaign, gm(), "Mestre", "Mesa", "").unwrap();
        let mut entropy = Rng(seed + 1000);
        let players: Vec<PlayerId> = [2, 3].map(|n| PlayerId::from_bytes([n; 32])).into();
        for (n, &player) in players.iter().enumerate() {
            let mut env = Env {
                now_ms: 0,
                entropy: &mut entropy,
            };
            let add = Command::AddMember {
                player,
                name: format!("J{n}"),
            };
            state = cantinho_core::command::apply(&state, gm(), &add, &mut env).unwrap();
        }
        let mut world = World {
            authority: Authority::new(state),
            players: players
                .iter()
                .map(|&p| (p, Replica::new(campaign, p, gm())))
                .collect(),
            network: VecDeque::new(),
            entropy,
            issued: 0,
        };

        let mut commands = 0;
        while commands < 100 {
            match rng.below(10) {
                0..=3 => {
                    world.random_command(&mut rng);
                    commands += 1;
                }
                4 => world.connect(players[rng.below(players.len())]),
                _ if world.network.is_empty() => {}
                kind => {
                    let index = rng.below(world.network.len());
                    let message = world.network.remove(index).unwrap();
                    match kind {
                        5 => {} // perdida
                        6 => {
                            // repetida: entregue agora e de novo depois
                            world.network.push_back(Message {
                                from: message.from,
                                to: message.to,
                                bytes: message.bytes.clone(),
                            });
                            world.deliver(message);
                        }
                        _ => world.deliver(message),
                    }
                }
            }
        }

        // rede perfeita até as filas esvaziarem
        for _ in 0..3 {
            for &player in &players {
                world.connect(player);
            }
            let mut steps = 0;
            while let Some(message) = world.network.pop_front() {
                world.deliver(message);
                steps += 1;
                assert!(steps < 100_000, "semente {seed}: a rede não esvazia");
            }
        }

        for &player in &players {
            let replica = &world.players[&player];
            assert_eq!(
                replica.view(),
                view_for(world.authority.state(), player).as_ref(),
                "semente {seed}"
            );
            assert!(replica.pending().is_empty(), "semente {seed}: fila cheia");
            // e o contrário: o que o dono vê como compartilhado chega ao mestre
            if let Some(view) = replica.view() {
                let note = replica.note();
                let reaches =
                    note.with_gm || note.with.iter().any(|p| view.members.contains_key(p));
                assert_eq!(
                    reaches,
                    world.authority.state().notes.contains_key(&player),
                    "semente {seed}: compartilhada só na tela"
                );
            }
            // o que o mestre guarda de uma nota é sempre o que o dono quer compartilhar agora
            if let Some(shared) = world.authority.state().notes.get(&player) {
                assert!(
                    replica.note().is_shared(),
                    "semente {seed}: nota recolhida continua"
                );
                assert_eq!(
                    shared.content,
                    replica.note().content,
                    "semente {seed}: nota velha"
                );
            }
        }
        let mut tags: Vec<i32> = world
            .authority
            .state()
            .rolls
            .iter()
            .map(|r| r.spec.modifier)
            .collect();
        let total = tags.len();
        tags.sort_unstable();
        tags.dedup();
        assert_eq!(
            tags.len(),
            total,
            "semente {seed}: rolagem aplicada duas vezes"
        );
    }
}
