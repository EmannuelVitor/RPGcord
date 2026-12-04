//! O mapa visto pelos comandos e pelas visões.

use serde_json::json;

use crate::command::tests::*;
use crate::command::Command;
use crate::error::ErrorCode::*;
use crate::map::{Area, Light, Scene, SceneView};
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
    assert!(raw.as_object_mut().unwrap().remove("scene").is_some());
    assert_eq!(serde_json::from_value::<State>(raw).unwrap(), table());
}
