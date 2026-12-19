//! Um participante que passa a jogar por outro aparelho.

use serde_json::json;

use crate::authority::Authority;
use crate::command::tests::*;
use crate::error::ErrorCode;
use crate::id::PlayerId;
use crate::note::Note;
use crate::protocol::{decode, Body, Transition};
use crate::state::{Character, State};

const NEW: u8 = 77;

/// A mesa de sempre, com uma ficha, um pino travado e uma nota de A.
fn playing() -> State {
    let mut s = table();
    let a = who(A);
    let character: Character = serde_json::from_value(json!({
        "id": id(5), "owner": a, "name": "Lia", "controllers": [a], "fields": {}
    }))
    .unwrap();
    s.characters.insert(id(5), character);
    s.members.get_mut(&a).unwrap().character = Some(id(5));
    let token = serde_json::from_value(json!({"id": id(6), "x": 1.0, "y": 1.0, "locked_by": a,
        "kind": {"hero": {"character": id(5)}}}))
    .unwrap();
    s.tokens.insert(id(6), token);
    let note = Note {
        content: "achei a chave".into(),
        with_gm: true,
        ..Note::default()
    };
    s.notes.insert(a, note);
    s.note_seq.insert(a, 4);
    s
}

fn moved(state: &State, from: PlayerId, to: PlayerId) -> Result<Transition<Authority>, ErrorCode> {
    Authority::new(state.clone()).move_member(from, to)
}

#[test]
fn characters_tokens_and_notes_follow() {
    let before = playing();
    let (a, new) = (who(A), who(NEW));
    let next = moved(&before, a, new).unwrap().next;
    let s = next.state();
    assert!(!s.members.contains_key(&a));
    assert_eq!(s.members[&new], before.members[&a]);
    assert_eq!(s.characters[&id(5)].owner, new);
    assert!(s.characters[&id(5)].controllers.contains(&new));
    assert_eq!(s.tokens[&id(6)].locked_by, Some(new));
    assert_eq!(s.notes[&new], before.notes[&a]);
    assert_eq!(s.note_seq[&new], 4);
    assert!(s.revision > before.revision);
}

#[test]
fn the_new_device_receives_a_full_view() {
    let t = moved(&playing(), who(A), who(NEW)).unwrap();
    let to_new: Vec<_> = t.outbound.iter().filter(|m| m.to == who(NEW)).collect();
    assert_eq!(to_new.len(), 1);
    assert!(matches!(
        decode(&to_new[0].bytes).unwrap().body,
        Body::View { .. }
    ));
}

#[test]
fn the_old_device_receives_nothing_more() {
    let t = moved(&playing(), who(A), who(NEW)).unwrap();
    assert!(t.outbound.iter().all(|m| m.to != who(A)));
}

#[test]
fn the_master_cannot_be_moved() {
    let s = playing();
    assert_eq!(moved(&s, s.gm, who(NEW)).err(), Some(ErrorCode::Invalid));
}

#[test]
fn onto_an_existing_member_is_invalid() {
    let s = playing();
    let other = *s
        .members
        .keys()
        .find(|&&p| p != s.gm && p != who(A))
        .unwrap();
    assert_eq!(moved(&s, who(A), other).err(), Some(ErrorCode::Invalid));
}
