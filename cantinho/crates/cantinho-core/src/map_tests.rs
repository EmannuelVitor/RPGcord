//! O mapa visto pelos comandos e pelas visões.

use serde_json::json;

use crate::command::tests::*;
use crate::command::Command;
use crate::error::ErrorCode::*;
use crate::initiative::{Entry, Initiative};
use crate::map::{Area, Light, Scene, SceneView};
use crate::pieces::{Asset, Token, TokenKind};
use crate::state::State;
use crate::view::{diff, patch, view_for};

fn scene(change: impl FnOnce(&mut Scene)) -> Command {
    let mut scene = Scene::default();
    change(&mut scene);
    Command::SetScene {
        scene: Box::new(scene),
    }
}

fn area(x: f64, radius: f64) -> Area {
    Area { x, y: 10.0, radius }
}

fn light(n: u8) -> Light {
    serde_json::from_value(
        json!({"id": id(n), "name": "", "x": 500.0, "y": -1.0, "bright": 90.0,
        "dim": 1.0, "intensity": 7.0, "color": "amarelo", "enabled": true}),
    )
    .unwrap()
}

fn seen(state: &State, who_n: u8) -> SceneView {
    view_for(state, who(who_n)).unwrap().scene
}

#[test]
fn only_the_gm_sets_the_scene() {
    assert!(run(&table(), GM, scene(|_| {})).is_ok());
    assert_eq!(run(&table(), A, scene(|_| {})).unwrap_err(), Forbidden);
}

#[test]
fn scene_is_clamped_and_cleaned() {
    let s = run(
        &table(),
        GM,
        scene(|s| {
            s.name = " \u{202E} ".into();
            s.grid_size = 1;
            s.vision_radius = 900.0;
            s.ambient_light = -3.0;
            s.bounds.left = 200.0;
            s.lights = (0..60).map(light).collect();
            s.excluded = [who(A), who(STRANGER)].into();
        }),
    )
    .unwrap();
    let s = s.scene;
    assert_eq!(
        (
            s.name.as_str(),
            s.grid_size,
            s.vision_radius,
            s.ambient_light
        ),
        ("Nova cena", 8, 45.0, 0.0)
    );
    assert!(s.bounds.left <= s.bounds.right);
    assert_eq!(s.lights.len(), 40);
    let l = &s.lights[0];
    assert_eq!(
        (l.name.as_str(), l.x, l.y, l.dim, l.bright),
        ("Luz", 100.0, 0.0, 3.0, 3.0)
    );
    assert_eq!((l.intensity, l.color.as_str()), (1.0, "#ffd27a"));
    assert_eq!(s.excluded, [who(A)].into());
}

#[test]
fn covered_fog_areas_are_dropped_and_the_newest_240_stay() {
    let s = run(
        &table(),
        GM,
        scene(|s| s.revealed = vec![area(10.0, 10.0), area(11.0, 5.0), area(60.0, 5.0)]),
    )
    .unwrap();
    assert_eq!(s.scene.revealed, [area(10.0, 10.0), area(60.0, 5.0)]);
    let many = (0..300)
        .map(|n| area(f64::from(n % 100), f64::from(n / 100) * 0.001 + 0.1))
        .collect();
    let s = run(&table(), GM, scene(|s| s.revealed = many)).unwrap();
    assert!(s.scene.revealed.len() <= 240);
}

#[test]
fn a_player_left_out_receives_no_scene() {
    let before = table();
    let after = run(&before, GM, scene(|s| s.excluded = [who(A)].into())).unwrap();
    assert_eq!(seen(&after, A), SceneView::Away);
    assert!(matches!(seen(&after, B), SceneView::Here(_)));
    assert!(matches!(seen(&after, GM), SceneView::Here(_)));
    for (from, to) in [(&before, &after), (&after, &before)] {
        let (old, new) = (
            view_for(from, who(A)).unwrap(),
            view_for(to, who(A)).unwrap(),
        );
        assert_eq!(patch(&old, &diff(&old, &new)), Some(new));
    }
}

#[test]
fn removing_a_member_forgets_their_absence() {
    let s = run(&table(), GM, scene(|s| s.excluded = [who(A)].into())).unwrap();
    let s = run(&s, GM, Command::RemoveMember { player: who(A) }).unwrap();
    assert!(s.scene.excluded.is_empty());
}

#[test]
fn files_from_phase_two_still_open() {
    let mut raw = serde_json::to_value(table()).unwrap();
    for key in ["scene", "tokens", "assets"] {
        assert!(raw.as_object_mut().unwrap().remove(key).is_some(), "{key}");
    }
    assert_eq!(serde_json::from_value::<State>(raw).unwrap(), table());
}

fn hero(token: u8, character: u8) -> Token {
    serde_json::from_value(json!({"id": id(token), "x": 50.0, "y": 60.0, "kind": {"hero": {"character": id(character)}}}))
        .unwrap()
}

fn monster(token: u8, revealed: &[&str]) -> Token {
    serde_json::from_value(json!({"id": id(token), "x": 10.0, "y": 10.0, "kind": {"monster": {"name": "Lobo",
        "revealed": revealed, "sheet": {"level": 7, "hp": 20, "maxHp": 30, "attributes": [
            {"id": "a", "label": "Faro", "value": "ABERTO"}, {"id": "b", "label": "Medo", "value": "OCULTO"}]}}}}))
    .unwrap()
}

fn save(token: Token) -> Command {
    Command::SaveToken {
        token: Box::new(token),
    }
}

fn go(token: u8, x: f64, y: f64) -> Command {
    Command::MoveToken {
        id: id(token),
        x,
        y,
    }
}

fn lock(token: u8, locked: bool) -> Command {
    Command::LockToken {
        id: id(token),
        locked,
    }
}

fn asset(n: u8, hidden: bool) -> Command {
    let asset: Asset =
        serde_json::from_value(json!({"id": id(n), "name": "", "kind": "trap", "x": 500.0,
        "y": 1.0, "width": 900.0, "rotation": -999.0, "layer": 99, "hidden": hidden}))
        .unwrap();
    Command::SaveAsset {
        asset: Box::new(asset),
    }
}

/// A mesa com o pino 20 (herói de A, personagem 10) e o pino 30 (criatura).
fn board() -> State {
    let s = run(&table(), A, save(hero(20, 10))).unwrap();
    run(
        &s,
        GM,
        save(monster(30, &["health", "attribute:a", "attribute:zz"])),
    )
    .unwrap()
}

#[test]
fn players_only_place_and_move_what_they_control() {
    let s = board();
    assert_eq!(run(&s, B, save(hero(21, 10))).unwrap_err(), Forbidden);
    assert_eq!(run(&s, A, save(monster(31, &[]))).unwrap_err(), Forbidden);
    assert_eq!(run(&s, A, save(hero(20, 10))).unwrap_err(), Forbidden);
    assert_eq!(run(&s, GM, save(hero(21, 10))).unwrap_err(), Invalid);
    assert_eq!(run(&s, GM, save(hero(21, 99))).unwrap_err(), NotFound);
    assert!(run(&s, A, go(20, 1.0, 1.0)).is_ok());
    assert_eq!(run(&s, B, go(20, 1.0, 1.0)).unwrap_err(), Forbidden);
    assert_eq!(run(&s, A, go(30, 1.0, 1.0)).unwrap_err(), Forbidden);
    assert_eq!(
        run(&s, B, Command::DeleteToken { id: id(20) }).unwrap_err(),
        Forbidden
    );
    assert!(run(&s, A, Command::DeleteToken { id: id(20) }).is_ok());
    for command in [asset(40, false), Command::DeleteAsset { id: id(40) }] {
        assert_eq!(run(&s, A, command).unwrap_err(), Forbidden);
    }
}

#[test]
fn bounds_hold_players_but_not_the_gm() {
    let s = run(&board(), GM, scene(|s| s.bounds.enabled = true)).unwrap();
    let moved = run(&s, A, go(20, 0.0, 100.0)).unwrap();
    assert_eq!(
        (moved.tokens[&id(20)].x, moved.tokens[&id(20)].y),
        (3.0, 95.0)
    );
    let moved = run(&s, GM, go(20, 0.0, 100.0)).unwrap();
    assert_eq!(
        (moved.tokens[&id(20)].x, moved.tokens[&id(20)].y),
        (0.0, 100.0)
    );
}

#[test]
fn a_locked_token_only_moves_for_the_gm() {
    let s = run(&board(), A, lock(20, true)).unwrap();
    assert_eq!(run(&s, A, go(20, 1.0, 1.0)).unwrap_err(), Forbidden);
    assert!(run(&s, GM, go(20, 1.0, 1.0)).is_ok());
    assert!(run(&s, A, lock(20, false)).is_ok());
    let s = run(&board(), GM, lock(20, true)).unwrap();
    assert_eq!(run(&s, A, lock(20, false)).unwrap_err(), Forbidden);
    assert_eq!(run(&s, A, lock(20, true)).unwrap_err(), Forbidden);
}

#[test]
fn players_get_only_what_was_revealed() {
    let s = board();
    let wire = serde_json::to_string(&view_for(&s, who(A)).unwrap()).unwrap();
    assert!(wire.contains("ABERTO") && !wire.contains("OCULTO"));
    let view = view_for(&s, who(A)).unwrap();
    let TokenKind::Monster {
        sheet, revealed, ..
    } = &view.tokens[&id(30)].kind
    else {
        panic!()
    };
    assert_eq!((sheet.level, sheet.hp, sheet.max_hp), (0, 20, 30));
    assert_eq!(revealed.len(), 2);
    assert!(serde_json::to_string(&view_for(&s, who(GM)).unwrap())
        .unwrap()
        .contains("OCULTO"));
}

#[test]
fn hidden_things_are_not_sent_not_even_in_the_initiative() {
    let mut secret = monster(31, &[]);
    secret.hidden = true;
    let mut s = run(&board(), GM, save(secret)).unwrap();
    s = run(&s, GM, asset(40, true)).unwrap();
    let entry = Entry {
        id: id(50),
        token: Some(id(31)),
        name: "EMBOSCADA".into(),
        value: 3,
    };
    let initiative = Initiative {
        entries: vec![entry],
        active: Some(id(50)),
        round: 1,
        running: true,
    };
    s = run(&s, GM, Command::SetInitiative { initiative }).unwrap();
    let view = view_for(&s, who(A)).unwrap();
    assert!(!view.tokens.contains_key(&id(31)) && view.assets.is_empty());
    assert!(view.initiative.entries.is_empty() && view.initiative.active.is_none());
    assert_eq!(view_for(&s, who(GM)).unwrap().initiative.entries.len(), 1);
    assert_eq!(run(&s, A, go(31, 1.0, 1.0)).unwrap_err(), NotFound);
}

#[test]
fn a_player_left_out_sees_no_tokens_and_cannot_move() {
    let s = run(&board(), GM, asset(40, false)).unwrap();
    let s = run(&s, GM, scene(|s| s.excluded = [who(A)].into())).unwrap();
    let view = view_for(&s, who(A)).unwrap();
    assert!(view.tokens.is_empty() && view.assets.is_empty());
    // o pino de quem saiu também some para os outros
    assert!(!view_for(&s, who(B)).unwrap().tokens.contains_key(&id(20)));
    assert_eq!(run(&s, A, go(20, 1.0, 1.0)).unwrap_err(), Forbidden);
}

#[test]
fn assets_are_clamped_and_deleting_a_character_takes_its_token() {
    let s = run(&board(), GM, asset(40, false)).unwrap();
    let a = &s.assets[&id(40)];
    assert_eq!(
        (a.name.as_str(), a.x, a.width, a.rotation, a.layer),
        ("Asset sem nome", 100.0, 60.0, -180.0, 20)
    );
    let s = run(&s, GM, Command::DeleteCharacter { id: id(10) }).unwrap();
    assert!(!s.tokens.contains_key(&id(20)) && s.tokens.contains_key(&id(30)));
}

#[test]
fn board_limits_and_changes_roundtrip() {
    let mut s = board();
    for n in 100..198 {
        s = run(&s, GM, save(monster(n, &[]))).unwrap();
    }
    assert_eq!(run(&s, GM, save(monster(250, &[]))).unwrap_err(), Full);
    let next = run(&s, GM, go(30, 2.0, 2.0)).unwrap();
    let (old, new) = (
        view_for(&s, who(B)).unwrap(),
        view_for(&next, who(B)).unwrap(),
    );
    let delta = diff(&old, &new);
    assert_eq!(delta.tokens.set.len(), 1);
    assert_eq!(patch(&old, &delta), Some(new));
}

#[test]
fn the_owner_keeps_their_token_even_without_control() {
    let s = run(
        &board(),
        GM,
        Command::LinkCharacter {
            player: who(A),
            character: None,
        },
    )
    .unwrap();
    assert!(run(&s, A, go(20, 1.0, 1.0)).is_ok());
    assert!(run(&s, A, Command::DeleteToken { id: id(20) }).is_ok());
}

#[test]
fn only_the_owner_or_the_sole_controller_removes_a_token() {
    let link = Command::LinkCharacter {
        player: who(B),
        character: Some(id(10)),
    };
    let s = run(&board(), GM, link).unwrap();
    assert!(run(&s, B, go(20, 1.0, 1.0)).is_ok());
    assert_eq!(
        run(&s, B, Command::DeleteToken { id: id(20) }).unwrap_err(),
        Forbidden
    );
    assert!(run(&s, A, Command::DeleteToken { id: id(20) }).is_ok());
}

#[test]
fn the_initiative_does_not_tell_hidden_from_removed() {
    let entry = Entry {
        id: id(50),
        token: Some(id(30)),
        name: "Lobo".into(),
        value: 3,
    };
    let initiative = Initiative {
        entries: vec![entry],
        active: None,
        round: 1,
        running: true,
    };
    let s = run(&board(), GM, Command::SetInitiative { initiative }).unwrap();
    let mut hidden = monster(30, &[]);
    hidden.hidden = true;
    let hidden = run(&s, GM, save(hidden)).unwrap();
    let removed = run(&s, GM, Command::DeleteToken { id: id(30) }).unwrap();
    for s in [&hidden, &removed] {
        assert!(view_for(s, who(A)).unwrap().initiative.entries.is_empty());
    }
}
