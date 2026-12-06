//! Iniciativa, diário, bestiário e NPCs vistos pelos comandos.

use serde_json::json;

use crate::bestiary::{Creature, Npc};
use crate::command::tests::*;
use crate::command::Command;
use crate::error::ErrorCode::{self, *};
use crate::initiative::{Entry, Initiative};
use crate::state::State;
use crate::view::{diff, patch, view_for};

fn entry(n: u8, name: &str, value: i32) -> Entry {
    Entry {
        id: id(n),
        token: None,
        name: name.into(),
        value,
    }
}

fn set(entries: Vec<Entry>, active: Option<u8>, round: u32) -> Command {
    Command::SetInitiative {
        initiative: Initiative {
            entries,
            active: active.map(id),
            round,
            running: true,
        },
    }
}

fn creature(n: u8, name: &str) -> Creature {
    serde_json::from_value(json!({"id": id(n), "name": name, "color": "vermelho",
        "sheet": {"level": 5000, "hp": 40, "maxHp": 30,
            "attributes": [{"id":"a","label":"","value":"SEGREDO-CRIATURA"}]}}))
    .unwrap()
}

fn npc(n: u8, name: &str) -> Npc {
    serde_json::from_value(json!({"id": id(n), "name": name, "notes": "SEGREDO-NPC",
        "tags": [" a ", "a", "", "b"]}))
    .unwrap()
}

fn names(s: &State) -> Vec<&str> {
    s.initiative
        .entries
        .iter()
        .map(|e| e.name.as_str())
        .collect()
}

#[test]
fn only_the_gm_changes_the_new_things() {
    let s = run(
        &table(),
        GM,
        Command::SaveCreature {
            creature: creature(40, "Lobo"),
        },
    )
    .unwrap();
    let s = run(
        &s,
        GM,
        Command::SaveNpc {
            npc: npc(41, "Ferreiro"),
        },
    )
    .unwrap();
    let commands = [
        Command::SetJournal {
            content: "dia 1".into(),
        },
        set(vec![entry(1, "x", 1)], None, 1),
        Command::AdvanceInitiative { forward: true },
        Command::SaveCreature {
            creature: creature(42, "Urso"),
        },
        Command::DeleteCreature { id: id(40) },
        Command::SaveNpc {
            npc: npc(43, "Guarda"),
        },
        Command::DeleteNpc { id: id(41) },
    ];
    for command in commands {
        assert!(run(&s, GM, command.clone()).is_ok(), "{command:?}");
        let refused: [(u8, ErrorCode); 2] = [(A, Forbidden), (STRANGER, NotMember)];
        for (who_n, want) in refused {
            assert_eq!(
                run(&s, who_n, command.clone()).unwrap_err(),
                want,
                "{command:?}"
            );
        }
    }
    assert_eq!(
        run(&s, GM, Command::DeleteCreature { id: id(99) }).unwrap_err(),
        NotFound
    );
    assert_eq!(
        run(&s, GM, Command::DeleteNpc { id: id(99) }).unwrap_err(),
        NotFound
    );
}

#[test]
fn initiative_is_ordered_and_limited() {
    let s = run(
        &table(),
        GM,
        set(
            vec![
                entry(1, "bia", 5),
                entry(2, "Ana", 5),
                entry(3, "Zé", 99_999),
                entry(3, "repetido", 1),
                entry(4, " ", -99_999),
            ],
            Some(9),
            1,
        ),
    )
    .unwrap();
    assert_eq!(names(&s), ["Zé", "Ana", "bia", "Sem nome"]);
    assert_eq!(
        (s.initiative.entries[0].value, s.initiative.entries[3].value),
        (9999, -9999)
    );
    assert_eq!(s.initiative.active, None);
    let many = (0..150).map(|n| entry(n, "x", 1)).collect();
    assert_eq!(
        run(&table(), GM, set(many, None, 1))
            .unwrap()
            .initiative
            .entries
            .len(),
        100
    );
}

#[test]
fn initiative_advances_and_goes_back_like_the_original() {
    let mut s = run(
        &table(),
        GM,
        set(vec![entry(1, "a", 2), entry(2, "b", 1)], None, 0),
    )
    .unwrap();
    let mut seen = Vec::new();
    for forward in [true, true, true, false, false, false] {
        s = run(&s, GM, Command::AdvanceInitiative { forward }).unwrap();
        seen.push((s.initiative.active, s.initiative.round));
    }
    let (a, b) = (Some(id(1)), Some(id(2)));
    assert_eq!(seen, [(a, 1), (b, 1), (a, 2), (b, 1), (a, 1), (b, 1)]);
    let empty = run(&table(), GM, Command::AdvanceInitiative { forward: true }).unwrap();
    assert_eq!(empty.initiative, Initiative::default());
}

#[test]
fn creatures_and_npcs_are_cleaned() {
    let s = run(
        &table(),
        GM,
        Command::SaveCreature {
            creature: creature(40, "  "),
        },
    )
    .unwrap();
    let c = &s.creatures[&id(40)];
    assert_eq!(
        (c.name.as_str(), c.initials.as_str(), c.color.as_str()),
        ("Criatura sem nome", "CS", "#b75252")
    );
    assert_eq!((c.sheet.level, c.sheet.hp, c.sheet.max_hp), (999, 30, 30));
    assert_eq!(c.sheet.attributes[0].label, "Informação");
    let s = run(&s, GM, Command::SaveNpc { npc: npc(41, "") }).unwrap();
    let n = &s.npcs[&id(41)];
    assert_eq!(
        (n.name.as_str(), n.tags.clone()),
        ("NPC sem nome", vec!["a".to_string(), "b".into()])
    );
    assert_eq!((n.created_at, n.updated_at), (1000, 1000));
}

#[test]
fn bestiary_and_npcs_hold_at_most_200() {
    let mut s = table();
    for n in 0..200 {
        s = run(
            &s,
            GM,
            Command::SaveCreature {
                creature: creature(n, "c"),
            },
        )
        .unwrap();
        s = run(&s, GM, Command::SaveNpc { npc: npc(n, "n") }).unwrap();
    }
    let more = Command::SaveCreature {
        creature: creature(250, "c"),
    };
    assert_eq!(run(&s, GM, more).unwrap_err(), Full);
    assert_eq!(
        run(&s, GM, Command::SaveNpc { npc: npc(250, "n") }).unwrap_err(),
        Full
    );
    assert!(run(
        &s,
        GM,
        Command::SaveNpc {
            npc: npc(3, "editado")
        }
    )
    .is_ok());
}

#[test]
fn players_see_journal_and_initiative_but_no_secrets() {
    let s0 = table();
    let mut s = run(
        &s0,
        GM,
        Command::SetJournal {
            content: "a".repeat(30_000),
        },
    )
    .unwrap();
    s = run(&s, GM, set(vec![entry(1, "a", 2)], Some(1), 1)).unwrap();
    s = run(
        &s,
        GM,
        Command::SaveCreature {
            creature: creature(40, "Lobo"),
        },
    )
    .unwrap();
    s = run(
        &s,
        GM,
        Command::SaveNpc {
            npc: npc(41, "Ferreiro"),
        },
    )
    .unwrap();
    for who_n in [GM, A] {
        let view = view_for(&s, who(who_n)).unwrap();
        assert_eq!(
            (view.journal.len(), view.initiative.entries.len()),
            (20_000, 1)
        );
        let wire = serde_json::to_string(&view).unwrap();
        assert!(!wire.contains("SEGREDO"));
    }
    let (old, new) = (
        view_for(&s0, who(A)).unwrap(),
        view_for(&s, who(A)).unwrap(),
    );
    let delta = diff(&old, &new);
    assert!(!serde_json::to_string(&delta).unwrap().contains("SEGREDO"));
    assert_eq!(patch(&old, &delta), Some(new));
}

#[test]
fn files_from_phase_one_still_open() {
    let mut raw = serde_json::to_value(table()).unwrap();
    for key in [
        "journal",
        "initiative",
        "creatures",
        "npcs",
        "notes",
        "note_seq",
    ] {
        assert!(raw.as_object_mut().unwrap().remove(key).is_some(), "{key}");
    }
    let state: State = serde_json::from_value(raw).unwrap();
    assert_eq!(state, table());
}

#[test]
fn a_creature_keeps_only_a_valid_image() {
    let mut with = creature(40, "Lobo");
    with.image = serde_json::from_value(json!({"hash":"a".repeat(64),"width":10,"height":10})).ok();
    assert_eq!(with.normalized().image, with.image);
    with.image = serde_json::from_value(json!({"hash":"../x","width":10,"height":10})).ok();
    assert_eq!(with.normalized().image, None);
}
