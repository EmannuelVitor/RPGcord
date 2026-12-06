//! O aplicativo sem rede.

mod common;

use cantinho_app::Error;
use cantinho_core::error::ErrorCode;
use common::*;
use serde_json::json;

const INVALID: Error = Error::Engine(ErrorCode::Invalid);

#[test]
fn a_new_device_has_no_name_and_remembers_it() {
    let dir = Dir::new();
    let mut app = dir.open();
    let first = state(&mut app, None);
    assert_eq!(first.name, None);
    app.set_name("  Lia ").unwrap();
    drop(app);
    let again = state(&mut dir.open(), None);
    assert_eq!((again.name.as_deref(), again.me), (Some("Lia"), first.me));
}

#[test]
fn blank_names_are_refused() {
    let dir = Dir::new();
    let mut app = dir.open();
    assert_eq!(app.set_name("   "), Err(INVALID));
    assert_eq!(app.create_campaign("Mesa", "").err(), Some(INVALID));
    app.set_name("Lia").unwrap();
    assert_eq!(app.create_campaign("  ", "").err(), Some(INVALID));
    assert!(state(&mut app, None).campaigns.is_empty());
}

#[test]
fn campaigns_are_created_renamed_and_deleted() {
    let dir = Dir::new();
    let mut app = named(&dir, "Lia");
    let id = app.create_campaign("Mesa", "").unwrap();
    app.execute(
        id,
        json!({"type":"rename_campaign","name":"Torre","description":""}),
    )
    .unwrap();
    let seen = state(&mut app, Some(id));
    assert_eq!(seen.snapshot.unwrap().view.unwrap().name, "Torre");
    assert!(seen.campaigns[0].summary.is_gm && !seen.campaigns[0].has_code);
    app.delete(id).unwrap();
    drop(app);
    assert!(state(&mut dir.open(), None).campaigns.is_empty());
}

#[test]
fn an_unknown_command_is_invalid() {
    let dir = Dir::new();
    let mut app = named(&dir, "Lia");
    let id = app.create_campaign("Mesa", "").unwrap();
    assert_eq!(app.execute(id, json!({"type":"nada"})), Err(INVALID));
}

#[test]
fn backup_restores_only_with_consent() {
    let dir = Dir::new();
    let mut app = named(&dir, "Lia");
    let id = app.create_campaign("Mesa", "").unwrap();
    let copy = app.backup(id).unwrap();
    app.execute(
        id,
        json!({"type":"rename_campaign","name":"Depois","description":""}),
    )
    .unwrap();
    assert_eq!(app.restore(&copy, false), Err(Error::Exists));
    let name =
        |app: &mut cantinho_app::App| state(app, Some(id)).snapshot.unwrap().view.unwrap().name;
    assert_eq!(name(&mut app), "Depois");
    assert_eq!(app.restore(&copy, true), Ok(id));
    assert_eq!(name(&mut app), "Mesa");
    app.delete(id).unwrap();
    assert_eq!(app.restore(&copy, false), Ok(id));
    assert_eq!(
        app.restore(b"lixo", true),
        Err(Error::Engine(ErrorCode::Protocol))
    );
}

#[test]
fn errors_reach_the_screen_as_codes() {
    assert_eq!(serde_json::to_value(INVALID).unwrap(), json!("invalid"));
    assert_eq!(
        serde_json::to_value(Error::Exists).unwrap(),
        json!("exists")
    );
    assert_eq!(
        serde_json::to_value(Error::Lan(cantinho_lan::LanError::Busy)).unwrap(),
        json!("busy")
    );
}

#[test]
fn a_damaged_config_is_not_overwritten() {
    let dir = Dir::new();
    drop(named(&dir, "Lia"));
    let file = dir.0.join("config.json");
    std::fs::write(&file, "{").unwrap();
    let got = cantinho_app::App::open(dir.0.clone(), cantinho_lan::silent());
    assert_eq!(got.err(), Some(Error::Engine(ErrorCode::Storage)));
    assert_eq!(std::fs::read(&file).unwrap(), b"{");
}

#[test]
fn an_image_is_kept_and_read_back() {
    let dir = Dir::new();
    let mut app = named(&dir, "Lia");
    let image = app.add_image(WEBP, 20, 10).unwrap();
    assert_eq!(app.image(&image.hash).as_deref(), Some(WEBP));
    assert_eq!(app.add_image(b"nada", 1, 1).err(), Some(INVALID));
}

#[test]
fn a_new_sheet_shows_the_initial_values() {
    let dir = Dir::new();
    let mut app = named(&dir, "Lia");
    let id = app.create_campaign("Mesa", "").unwrap();
    let sheet = "00000000000000000000000000000001";
    app.execute(
        id,
        json!({"type":"create_character","id":sheet,"owner":null,"name":"Lia","fields":{}}),
    )
    .unwrap();
    let view = state(&mut app, Some(id)).snapshot.unwrap().view.unwrap();
    let filled = view.characters.values().next().unwrap().fields.len();
    assert_eq!(filled, view.template.fields.len());
}

#[test]
fn the_catalog_brings_dice_and_ready_templates() {
    let catalog = cantinho_app::catalog();
    assert_eq!(catalog.dice, [4, 6, 8, 10, 12, 20, 100]);
    assert_eq!(catalog.presets[0].id, "rpgcord-universal");
    assert_eq!(catalog.presets.len(), 6);
}
