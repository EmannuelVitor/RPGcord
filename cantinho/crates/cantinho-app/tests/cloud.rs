//! As campanhas na conta, com dois aparelhos e uma nuvem de mentira.

mod common;

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Mutex,
};

use cantinho_app::{App, CloudState, Keep};
use cantinho_cloud::{digest, CloudError, Head, Put, Remote, Stored};
use cantinho_core::{id::Id, map::Scene};
use common::*;
use serde_json::json;

#[derive(Default)]
struct Sky {
    rows: BTreeMap<String, Stored>,
    images: BTreeMap<String, Vec<u8>>,
    lose_answer: bool,
    images_down: bool,
}

struct Fake<'a>(&'static str, &'a Mutex<Sky>);

impl Remote for Fake<'_> {
    fn user(&self) -> &str {
        self.0
    }
    fn list(&self) -> Result<Vec<Head>, CloudError> {
        Ok(self
            .1
            .lock()
            .unwrap()
            .rows
            .values()
            .map(|s| s.head.clone())
            .collect())
    }
    fn fetch(&self, id: &str) -> Result<Option<Stored>, CloudError> {
        Ok(self.1.lock().unwrap().rows.get(id).cloned())
    }
    fn put(
        &self,
        id: &str,
        name: &str,
        body: &str,
        base: Option<&Head>,
    ) -> Result<Put, CloudError> {
        let mut sky = self.1.lock().unwrap();
        let there = sky.rows.get(id).map(|s| (s.head.version, &s.head.digest));
        if there != base.map(|head| (head.version, &head.digest)) {
            return Ok(Put::Stale);
        }
        let version = base.map_or(0, |head| head.version) + 1;
        let head = Head {
            id: id.into(),
            name: name.into(),
            version,
            digest: digest(body.as_bytes()),
        };
        sky.rows.insert(
            id.into(),
            Stored {
                head,
                body: body.into(),
            },
        );
        if std::mem::take(&mut sky.lose_answer) {
            return Err(CloudError::Offline);
        }
        Ok(Put::Saved(version))
    }
    fn delete(&self, id: &str) -> Result<(), CloudError> {
        self.1.lock().unwrap().rows.remove(id);
        Ok(())
    }
    fn images(&self) -> Result<BTreeSet<String>, CloudError> {
        Ok(self.1.lock().unwrap().images.keys().cloned().collect())
    }
    fn put_image(&self, hash: &str, bytes: &[u8]) -> Result<(), CloudError> {
        let mut sky = self.1.lock().unwrap();
        if sky.images_down {
            return Err(CloudError::Offline);
        }
        sky.images.insert(hash.into(), bytes.into());
        Ok(())
    }
    fn get_image(&self, hash: &str) -> Result<Vec<u8>, CloudError> {
        let sky = self.1.lock().unwrap();
        if sky.images_down {
            return Err(CloudError::Offline);
        }
        sky.images.get(hash).cloned().ok_or(CloudError::Refused)
    }
}

struct Two {
    _dirs: (Dir, Dir),
    pc: App,
    phone: App,
    id: Id,
    sky: Mutex<Sky>,
}

fn two() -> Two {
    let dirs = (Dir::new(), Dir::new());
    let mut pc = named(&dirs.0, "Lia");
    let phone = named(&dirs.1, "Lia");
    let id = pc.create_campaign("Mina", "").unwrap();
    Two {
        _dirs: dirs,
        pc,
        phone,
        id,
        sky: Mutex::default(),
    }
}

fn rename(app: &mut App, id: Id, name: &str) {
    app.execute(
        id,
        json!({"type":"rename_campaign","name":name,"description":""}),
    )
    .unwrap();
}

fn names(app: &mut App) -> Vec<String> {
    let mut names: Vec<String> = state(app, None)
        .campaigns
        .into_iter()
        .filter_map(|c| c.summary.name)
        .collect();
    names.sort();
    names
}

fn cloud_of(app: &mut App, id: Id) -> Option<CloudState> {
    let all = state(app, None).campaigns;
    all.into_iter().find(|c| c.summary.campaign == id)?.cloud
}

impl Two {
    fn pc_sync(&self) {
        self.pc.cloud().sync(&Fake("u1", &self.sky)).unwrap();
    }
    fn phone_sync(&self) {
        self.phone.cloud().sync(&Fake("u1", &self.sky)).unwrap();
    }
    fn on_both(&self) {
        self.pc
            .cloud()
            .send(&Fake("u1", &self.sky), self.id)
            .unwrap();
        self.phone
            .cloud()
            .download(&Fake("u1", &self.sky), self.id)
            .unwrap();
    }
    fn add_scene_image(&mut self) -> String {
        let image = self.pc.add_image(WEBP, 10, 10).unwrap();
        let scene = Scene {
            image: Some(image.clone()),
            ..Scene::default()
        };
        self.pc
            .execute(self.id, json!({"type":"set_scene","scene":scene}))
            .unwrap();
        image.hash
    }
}

#[test]
fn nothing_uploads_until_asked() {
    let t = two();
    t.pc_sync();
    assert!(t.sky.lock().unwrap().rows.is_empty());
}

#[test]
fn second_device_downloads_with_sheets_and_images() {
    let mut t = two();
    let hash = t.add_scene_image();
    t.phone_sync();
    t.pc.cloud().send(&Fake("u1", &t.sky), t.id).unwrap();
    t.phone_sync();
    assert_eq!(cloud_of(&mut t.phone, t.id), Some(CloudState::RemoteOnly));
    t.phone.cloud().download(&Fake("u1", &t.sky), t.id).unwrap();
    assert_eq!(names(&mut t.phone), ["Mina"]);
    assert!(t.phone.image(&hash).is_some());
    assert_eq!(cloud_of(&mut t.phone, t.id), Some(CloudState::Synced));
}

#[test]
fn edit_on_one_reaches_the_other() {
    let mut t = two();
    t.on_both();
    rename(&mut t.phone, t.id, "Torre");
    t.phone_sync();
    t.pc_sync();
    assert_eq!(names(&mut t.pc), ["Torre"]);
    assert_eq!(cloud_of(&mut t.pc, t.id), Some(CloudState::Synced));
}

#[test]
fn both_edited_is_conflict() {
    let mut t = two();
    t.on_both();
    rename(&mut t.phone, t.id, "Torre");
    rename(&mut t.pc, t.id, "Porto");
    t.phone_sync();
    t.pc_sync();
    assert_eq!(cloud_of(&mut t.pc, t.id), Some(CloudState::Conflict));
    assert_eq!(names(&mut t.pc), ["Porto"]);
}

#[test]
fn keep_mine_saves_cloud_side_as_copy() {
    let mut t = two();
    t.on_both();
    rename(&mut t.phone, t.id, "Torre");
    rename(&mut t.pc, t.id, "Porto");
    t.phone_sync();
    t.pc.cloud()
        .resolve(&Fake("u1", &t.sky), t.id, Keep::Mine)
        .unwrap();
    assert_eq!(names(&mut t.pc), ["Porto", "Torre (cópia)"]);
    t.phone_sync();
    assert_eq!(names(&mut t.phone), ["Porto"]);
}

#[test]
fn keep_cloud_saves_local_side_as_copy() {
    let mut t = two();
    t.on_both();
    rename(&mut t.phone, t.id, "Torre");
    rename(&mut t.pc, t.id, "Porto");
    t.phone_sync();
    t.pc.cloud()
        .resolve(&Fake("u1", &t.sky), t.id, Keep::Cloud)
        .unwrap();
    assert_eq!(names(&mut t.pc), ["Porto (cópia)", "Torre"]);
}

#[test]
fn lost_response_is_not_a_conflict() {
    let mut t = two();
    t.on_both();
    rename(&mut t.pc, t.id, "Porto");
    t.sky.lock().unwrap().lose_answer = true;
    assert!(t.pc.cloud().sync(&Fake("u1", &t.sky)).is_err());
    rename(&mut t.pc, t.id, "Porto Velho");
    t.pc_sync();
    t.pc_sync();
    assert_eq!(cloud_of(&mut t.pc, t.id), Some(CloudState::Synced));
    t.phone_sync();
    assert_eq!(names(&mut t.phone), ["Porto Velho"]);
}

#[test]
fn failed_image_upload_does_not_publish_state() {
    let mut t = two();
    t.add_scene_image();
    t.sky.lock().unwrap().images_down = true;
    assert!(t.pc.cloud().send(&Fake("u1", &t.sky), t.id).is_err());
    assert!(t.sky.lock().unwrap().rows.is_empty());
    t.sky.lock().unwrap().images_down = false;
    t.pc_sync();
    assert_eq!(t.sky.lock().unwrap().rows.len(), 1);
}

#[test]
fn failed_image_download_retries_later() {
    let mut t = two();
    let hash = t.add_scene_image();
    t.pc.cloud().send(&Fake("u1", &t.sky), t.id).unwrap();
    t.sky.lock().unwrap().images_down = true;
    t.phone.cloud().download(&Fake("u1", &t.sky), t.id).unwrap();
    assert!(t.phone.image(&hash).is_none());
    t.sky.lock().unwrap().images_down = false;
    t.phone_sync();
    assert!(t.phone.image(&hash).is_some());
}

#[test]
fn other_account_does_not_upload() {
    let mut t = two();
    t.on_both();
    rename(&mut t.pc, t.id, "Porto");
    let other = Mutex::new(Sky::default());
    t.pc.cloud().sync(&Fake("u2", &other)).unwrap();
    assert!(other.lock().unwrap().rows.is_empty());
    assert_eq!(cloud_of(&mut t.pc, t.id), Some(CloudState::Local));
}

#[test]
fn deleted_remotely_stays_local() {
    let mut t = two();
    t.on_both();
    t.phone.cloud().delete(&Fake("u1", &t.sky), t.id).unwrap();
    rename(&mut t.pc, t.id, "Porto");
    t.pc_sync();
    assert!(t.sky.lock().unwrap().rows.is_empty());
    assert_eq!(names(&mut t.pc), ["Porto"]);
    assert_eq!(cloud_of(&mut t.pc, t.id), Some(CloudState::Gone));
}

#[test]
fn the_masters_private_note_travels() {
    let mut t = two();
    t.on_both();
    t.pc.save_note(
        t.id,
        json!({"content":"o rei mente","with_gm":false,"with":[]}),
    )
    .unwrap();
    t.pc_sync();
    t.phone_sync();
    let seen = state(&mut t.phone, Some(t.id)).snapshot.unwrap();
    assert_eq!(seen.note.content, "o rei mente");
}

#[test]
fn without_an_account_there_is_no_cloud_state() {
    let mut t = two();
    assert_eq!(cloud_of(&mut t.pc, t.id), None);
    t.pc_sync();
    t.pc.cloud().signed_out();
    assert_eq!(cloud_of(&mut t.pc, t.id), None);
}

/// Apagar e enviar de novo recomeça a contagem: a mesma versão pode ser outra campanha.
#[test]
fn a_recreated_row_with_the_same_version_is_a_conflict() {
    let mut t = two();
    t.on_both();
    t.phone.cloud().delete(&Fake("u1", &t.sky), t.id).unwrap();
    rename(&mut t.phone, t.id, "Torre");
    t.phone.cloud().send(&Fake("u1", &t.sky), t.id).unwrap();
    rename(&mut t.pc, t.id, "Porto");
    t.pc_sync();
    assert_eq!(
        t.sky.lock().unwrap().rows[&t.id.to_string()].head.name,
        "Torre"
    );
    assert_eq!(cloud_of(&mut t.pc, t.id), Some(CloudState::Conflict));
}

#[test]
fn a_recreated_row_with_a_lower_version_is_downloaded() {
    let mut t = two();
    t.on_both();
    rename(&mut t.pc, t.id, "Porto");
    t.pc_sync();
    t.phone_sync();
    t.phone.cloud().delete(&Fake("u1", &t.sky), t.id).unwrap();
    rename(&mut t.phone, t.id, "Torre");
    t.phone.cloud().send(&Fake("u1", &t.sky), t.id).unwrap();
    t.pc_sync();
    assert_eq!(names(&mut t.pc), ["Torre"]);
}
