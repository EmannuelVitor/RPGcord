//! Uma cópia que troca de aparelho.

use std::collections::{BTreeSet, VecDeque};

use super::*;
use crate::{
    dice::Outcome,
    pieces::TokenKind,
    state::{Character, Member, Roll},
};

fn p(n: u8) -> PlayerId {
    PlayerId::from_bytes([n; 32])
}
fn id(n: u8) -> Id {
    Id::parse(&format!("{n:032x}")).unwrap()
}

fn copy() -> Vec<u8> {
    let (old, ana) = (p(1), p(2));
    let mut state = State::new(id(1), old, "Mestre", "Mina", "").unwrap();
    state.members.insert(
        ana,
        Member {
            name: "Ana".into(),
            character: None,
            chat_color: Some(0),
        },
    );
    let mut hero = Character::new(id(2), old, "Brum");
    hero.controllers.insert(ana);
    state.characters.insert(hero.id, hero);
    state.scene.excluded = BTreeSet::from([old, ana]);
    let token: Token = serde_json::from_value(serde_json::json!({
        "id": id(3), "x": 0.0, "y": 0.0, "locked_by": old,
        "kind": TokenKind::Hero { character: id(2) },
    }))
    .unwrap();
    state.tokens.insert(token.id, token);
    state.rolls = VecDeque::from([Roll {
        id: id(4),
        player: old,
        player_name: "Mestre".into(),
        spec: serde_json::from_value(
            serde_json::json!({"sides": 20, "quantity": 1, "modifier": 0, "mode": "sum"}),
        )
        .unwrap(),
        outcome: serde_json::from_value::<Outcome>(
            serde_json::json!({"results": [7], "value": 7, "total": 7}),
        )
        .unwrap(),
        created_at: 1,
    }]);
    let shared = Note {
        content: "pista".into(),
        with_gm: false,
        with: BTreeSet::from([ana]),
    };
    state.notes.insert(old, shared.clone());
    state.note_seq.insert(old, 3);
    let mut authority = Authority::new(state);
    authority.note = shared;
    authority.backup()
}

#[test]
fn read_as_moves_every_reference() {
    let moved = Backup::read_as(&copy(), p(9)).unwrap();
    assert_eq!(moved.state.gm, p(9));
    let json = serde_json::to_string(&moved).unwrap();
    assert!(!json.contains(&p(1).to_string()), "{json}");
    assert_eq!(moved.state.characters[&id(2)].owner, p(9));
    assert_eq!(moved.state.tokens[&id(3)].locked_by, Some(p(9)));
    assert_eq!(moved.state.rolls[0].player, p(9));
    assert_eq!(moved.state.note_seq[&p(9)], 3);
    assert!(moved.state.notes.contains_key(&p(9)));
}

#[test]
fn read_as_keeps_other_players() {
    let moved = Backup::read_as(&copy(), p(9)).unwrap();
    assert_eq!(moved.state.members[&p(2)].name, "Ana");
    assert!(moved.state.characters[&id(2)].controllers.contains(&p(2)));
    assert!(moved.note.with.contains(&p(2)));
}

#[test]
fn read_as_refuses_when_new_owner_is_already_a_player() {
    assert_eq!(
        Backup::read_as(&copy(), p(2)).err(),
        Some(ErrorCode::Invalid)
    );
}

#[test]
fn read_as_same_owner_equals_read() {
    let a = Backup::read_as(&copy(), p(1)).unwrap();
    let b = Backup::read(&copy(), p(1)).unwrap();
    assert_eq!((a.state, a.note), (b.state, b.note));
}

#[test]
fn as_copy_changes_only_id_and_name() {
    let base = Backup::read(&copy(), p(1)).unwrap();
    let twin = Backup::read(&copy(), p(1))
        .unwrap()
        .as_copy(id(8), "Mina (cópia)");
    let mut expected = base.state;
    expected.id = id(8);
    expected.name = "Mina (cópia)".into();
    assert_eq!(twin.state, expected);
}

#[test]
fn read_still_refuses_other_gm() {
    assert_eq!(
        Backup::read(&copy(), p(9)).err(),
        Some(ErrorCode::Forbidden)
    );
}
