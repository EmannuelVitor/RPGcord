//! O que cada pessoa vê, e as diferenças entre duas visões dela.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    command::{write_fields, Command},
    id::{Id, PlayerId},
    initiative::Initiative,
    map::SceneView,
    note::{OwnNote, Sharing},
    pieces::{visible_assets, visible_tokens, Asset, Token, TokenKind},
    sheet::{default_value, shown_fields, Template},
    state::{Character, Member, Message, Music, Roll, State},
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct View {
    pub campaign: Id,
    pub name: String,
    pub description: String,
    pub gm: PlayerId,
    pub you: PlayerId,
    pub revision: u64,
    pub members: BTreeMap<PlayerId, Member>,
    pub template: Template,
    pub characters: BTreeMap<Id, Character>,
    pub rolls: Vec<Roll>,
    /// As mensagens que posso ler.
    #[serde(default)]
    pub chat: Vec<Message>,
    #[serde(default)]
    pub journal: String,
    #[serde(default)]
    pub music: Music,
    #[serde(default)]
    pub initiative: Initiative,
    /// Notas de outras pessoas compartilhadas comigo: só o texto.
    #[serde(default)]
    pub notes: BTreeMap<PlayerId, String>,
    /// O que o mestre guarda da minha nota.
    #[serde(default)]
    pub mine: OwnNote,
    #[serde(default)]
    pub scene: SceneView,
    #[serde(default)]
    pub tokens: BTreeMap<Id, Token>,
    #[serde(default)]
    pub assets: BTreeMap<Id, Asset>,
}

impl View {
    /// As imagens que esta pessoa precisa ter para desenhar o que vê.
    pub fn images(&self) -> BTreeSet<&str> {
        let scene = match &self.scene {
            SceneView::Here(scene) => scene.image.as_ref(),
            SceneView::Away => None,
        };
        let tokens = self.tokens.values().filter_map(|token| match &token.kind {
            TokenKind::Monster { image, .. } => image.as_ref(),
            TokenKind::Hero { .. } => None,
        });
        let assets = self
            .assets
            .values()
            .filter_map(|asset| asset.image.as_ref());
        let chat = self.chat.iter().filter_map(|m| m.image.as_ref());
        let portraits = self.characters.values().filter_map(|c| c.image.as_ref());
        scene
            .into_iter()
            .chain(portraits)
            .chain(tokens)
            .chain(assets)
            .chain(chat)
            .map(|image| image.hash.as_str())
            .collect()
    }
}

/// O que mudou num conjunto de coisas com ID.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Changes<T> {
    pub set: Vec<(Id, T)>,
    pub removed: Vec<Id>,
}

impl<T> Default for Changes<T> {
    fn default() -> Self {
        Changes {
            set: Vec::new(),
            removed: Vec::new(),
        }
    }
}

impl<T: Clone + PartialEq> Changes<T> {
    pub fn between(old: &BTreeMap<Id, T>, new: &BTreeMap<Id, T>) -> Changes<T> {
        Changes {
            set: new
                .iter()
                .filter(|(id, value)| old.get(id) != Some(value))
                .map(|(id, value)| (*id, value.clone()))
                .collect(),
            removed: old
                .keys()
                .filter(|id| !new.contains_key(id))
                .copied()
                .collect(),
        }
    }

    pub fn apply(&self, target: &mut BTreeMap<Id, T>) {
        for id in &self.removed {
            target.remove(id);
        }
        target.extend(self.set.iter().cloned());
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Delta {
    pub base: u64,
    pub revision: u64,
    pub meta: Option<(String, String)>,
    pub members: Option<BTreeMap<PlayerId, Member>>,
    pub template: Option<Template>,
    pub characters: Changes<Character>,
    pub rolls_added: Vec<Roll>,
    pub rolls_removed: Vec<Id>,
    #[serde(default)]
    pub chat_added: Vec<Message>,
    #[serde(default)]
    pub chat_removed: Vec<Id>,
    #[serde(default)]
    pub journal: Option<String>,
    #[serde(default)]
    pub music: Option<Music>,
    #[serde(default)]
    pub initiative: Option<Initiative>,
    #[serde(default)]
    pub notes: Option<BTreeMap<PlayerId, String>>,
    /// Vai sempre, com o valor atual.
    #[serde(default)]
    pub mine: OwnNote,
    #[serde(default)]
    pub scene: Option<SceneView>,
    #[serde(default)]
    pub tokens: Changes<Token>,
    #[serde(default)]
    pub assets: Changes<Asset>,
}

/// Quem não é membro não vê nada.
pub fn view_for(state: &State, who: PlayerId) -> Option<View> {
    if !state.members.contains_key(&who) {
        return None;
    }
    let characters = state
        .characters
        .iter()
        .map(|(id, character)| {
            let mut character = character.clone();
            character.fields = shown_fields(&state.template, &character.fields);
            (*id, character)
        })
        .collect();
    Some(View {
        campaign: state.id,
        name: state.name.clone(),
        description: state.description.clone(),
        gm: state.gm,
        you: who,
        revision: state.revision,
        members: state.members.clone(),
        template: state.template.clone(),
        characters,
        rolls: state.rolls.iter().cloned().collect(),
        chat: state
            .chat
            .iter()
            .filter(|m| m.read_by(who))
            .cloned()
            .collect(),
        journal: state.journal.clone(),
        music: state.music.clone(),
        mine: OwnNote {
            seq: state.note_seq.get(&who).copied().unwrap_or(0),
            held: state.notes.get(&who).map(|note| Sharing {
                with_gm: note.with_gm,
                with: note.with.clone(),
            }),
        },
        initiative: visible_initiative(state, who),
        tokens: visible_tokens(state, who),
        assets: visible_assets(state, who),
        scene: if who != state.gm && state.scene.excluded.contains(&who) {
            SceneView::Away
        } else {
            SceneView::Here(Box::new(state.scene.clone()))
        },
        notes: state
            .notes
            .iter()
            .filter(|(&author, note)| {
                author != who && (note.with.contains(&who) || (who == state.gm && note.with_gm))
            })
            .map(|(&author, note)| (author, note.content.clone()))
            .collect(),
    })
}

/// A visão como a tela a mostra: com as fichas criadas e editadas que ainda aguardam o mestre,
/// e com o valor inicial nos campos nunca preenchidos.
pub fn expect<'a>(view: &mut View, waiting: impl IntoIterator<Item = &'a Command>) {
    for command in waiting {
        match command {
            Command::CreateCharacter {
                id, name, fields, ..
            } if !view.characters.contains_key(id) => {
                let mut character = Character::new(*id, view.you, name);
                // quem decide se cabe é o mestre
                let _ = write_fields(&mut character, &view.template, fields);
                view.characters.insert(*id, character);
                if let Some(member) = view.members.get_mut(&view.you) {
                    member.character.get_or_insert(*id);
                }
            }
            Command::UpdateCharacter { id, name, fields } => {
                if let Some(character) = view.characters.get_mut(id) {
                    if let Some(name) = name {
                        character.rename(name);
                    }
                    let _ = write_fields(character, &view.template, fields);
                }
            }
            _ => {}
        }
    }
    for character in view.characters.values_mut() {
        for field in &view.template.fields {
            character
                .fields
                .entry(field.id.clone())
                .or_insert_with(|| default_value(field));
        }
    }
}

/// Para jogadores, sem as entradas ligadas a pinos ocultos: o nome já entregaria a surpresa.
fn visible_initiative(state: &State, who: PlayerId) -> Initiative {
    let mut initiative = state.initiative.clone();
    if who != state.gm {
        initiative.entries.retain(|entry| {
            let token = entry.token.and_then(|id| state.tokens.get(&id));
            token.is_none_or(|token| !token.hidden)
        });
        initiative.active = initiative
            .active
            .filter(|id| initiative.entries.iter().any(|e| e.id == *id));
    }
    initiative
}

/// Só o que mudou de `old` para `new`, duas visões da mesma pessoa.
pub fn diff(old: &View, new: &View) -> Delta {
    let meta = (old.name != new.name || old.description != new.description)
        .then(|| (new.name.clone(), new.description.clone()));
    let old_rolls: BTreeSet<Id> = old.rolls.iter().map(|r| r.id).collect();
    let new_rolls: BTreeSet<Id> = new.rolls.iter().map(|r| r.id).collect();
    let old_chat: BTreeSet<Id> = old.chat.iter().map(|m| m.id).collect();
    let new_chat: BTreeSet<Id> = new.chat.iter().map(|m| m.id).collect();
    Delta {
        chat_added: new
            .chat
            .iter()
            .filter(|m| !old_chat.contains(&m.id))
            .cloned()
            .collect(),
        chat_removed: old_chat.difference(&new_chat).copied().collect(),
        base: old.revision,
        revision: new.revision,
        meta,
        members: (old.members != new.members).then(|| new.members.clone()),
        template: (old.template != new.template).then(|| new.template.clone()),
        characters: Changes::between(&old.characters, &new.characters),
        rolls_added: new
            .rolls
            .iter()
            .filter(|r| !old_rolls.contains(&r.id))
            .cloned()
            .collect(),
        rolls_removed: old_rolls.difference(&new_rolls).copied().collect(),
        journal: (old.journal != new.journal).then(|| new.journal.clone()),
        music: (old.music != new.music).then(|| new.music.clone()),
        mine: new.mine.clone(),
        initiative: (old.initiative != new.initiative).then(|| new.initiative.clone()),
        notes: (old.notes != new.notes).then(|| new.notes.clone()),
        scene: (old.scene != new.scene).then(|| new.scene.clone()),
        tokens: Changes::between(&old.tokens, &new.tokens),
        assets: Changes::between(&old.assets, &new.assets),
    }
}

/// Aplica as diferenças. `None` quando elas partem de outra revisão.
pub fn patch(view: &View, delta: &Delta) -> Option<View> {
    if delta.base != view.revision {
        return None;
    }
    let mut next = view.clone();
    next.revision = delta.revision;
    if let Some((name, description)) = &delta.meta {
        next.name = name.clone();
        next.description = description.clone();
    }
    if let Some(members) = &delta.members {
        next.members = members.clone();
    }
    if let Some(template) = &delta.template {
        next.template = template.clone();
    }
    next.mine = delta.mine.clone();
    delta.tokens.apply(&mut next.tokens);
    delta.assets.apply(&mut next.assets);
    if let Some(scene) = &delta.scene {
        next.scene = scene.clone();
    }
    if let Some(journal) = &delta.journal {
        next.journal = journal.clone();
    }
    if let Some(music) = &delta.music {
        next.music = music.clone();
    }
    if let Some(initiative) = &delta.initiative {
        next.initiative = initiative.clone();
    }
    if let Some(notes) = &delta.notes {
        next.notes = notes.clone();
    }
    delta.characters.apply(&mut next.characters);
    next.rolls.retain(|r| !delta.rolls_removed.contains(&r.id));
    next.rolls.extend(delta.rolls_added.iter().cloned());
    next.chat.retain(|m| !delta.chat_removed.contains(&m.id));
    next.chat.extend(delta.chat_added.iter().cloned());
    Some(next)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::command::tests::*;
    use crate::command::Command;
    use crate::error::ErrorCode;
    use crate::protocol::{encode, Body, Envelope, MAX_MESSAGE_BYTES};
    use crate::sheet::{json_len, FieldValue, MAX_SHEET_BYTES};

    fn views(s: &State, who_n: u8) -> View {
        view_for(s, who(who_n)).unwrap()
    }

    #[test]
    fn stranger_gets_no_view() {
        assert!(view_for(&table(), who(STRANGER)).is_none());
        assert_eq!(views(&table(), A).you, who(A));
    }

    #[test]
    fn what_awaits_the_master_shows_with_initial_values_and_limits() {
        let template = json!({"fields":[
            {"id":"hp","category":"attributes","label":"Vida","type":"status","defaultValue":5,"max":10},
            {"id":"x","category":"skills","label":"X","type":"text"}]});
        let s = run(&table(), GM, Command::SetTemplate { template }).unwrap();
        let mut view = views(&s, B);
        let waiting = [
            create(11, None),
            update(11, &[("hp", json!({"current":99,"max":8}))]),
            update(99, &[]),
        ];
        expect(&mut view, waiting.iter());
        let mine = &view.characters[&id(11)];
        assert!(mine.owner == who(B) && mine.controllers.contains(&who(B)));
        assert_eq!(view.members[&who(B)].character, Some(id(11)));
        let status = |current, max| FieldValue::Status { current, max };
        assert_eq!(mine.fields["hp"], status(10.0, 8.0));
        assert_eq!(mine.fields["x"], FieldValue::Text(String::new()));
        // quem não foi editado mostra os valores iniciais
        assert_eq!(view.characters[&id(10)].fields["hp"], status(5.0, 5.0));
    }

    #[test]
    fn view_hides_fields_outside_template() {
        let mut s = run(&table(), A, update(10, &[("legacy-level", json!(2))])).unwrap();
        let template = json!({"fields":[{"id":"x","category":"skills","label":"X","type":"text"}]});
        s = run(&s, GM, Command::SetTemplate { template }).unwrap();
        assert!(views(&s, B).characters[&id(10)].fields.is_empty());
        assert!(!s.characters[&id(10)].fields.is_empty());
    }

    fn one_field(kind: &str) -> Command {
        Command::SetTemplate {
            template: json!({"fields":[
                {"id":"x","category":"skills","label":"X","type":kind,"min":0,"max":10}]}),
        }
    }

    #[test]
    fn view_never_shows_a_value_of_another_type() {
        let mut s = run(&table(), GM, one_field("richtext")).unwrap();
        s = run(&s, A, update(10, &[("x", json!("a\n".repeat(900)))])).unwrap();
        let as_text = run(&s, GM, one_field("text")).unwrap();
        let Some(FieldValue::Text(line)) = views(&as_text, B).characters[&id(10)]
            .fields
            .get("x")
            .cloned()
        else {
            panic!("texto esperado")
        };
        assert_eq!((line.chars().count(), line.contains('\n')), (500, false));
        let as_number = run(&s, GM, one_field("number")).unwrap();
        assert!(views(&as_number, B).characters[&id(10)].fields.is_empty());
        // o valor antigo continua guardado
        assert!(!as_number.characters[&id(10)].fields.is_empty());
    }

    /// Troca de modelos até o personagem 10 ter mais texto visível do que cabe numa ficha.
    fn oversized() -> State {
        let fields = |from: u8, to: u8| {
            let list: Vec<_> = (from..to)
                .map(|i| json!({"id":format!("r{i}"),"category":"skills","label":"x","type":"richtext"}))
                .collect();
            Command::SetTemplate {
                template: json!({ "fields": list }),
            }
        };
        let mut s = table();
        let big = json!("a".repeat(20_000));
        for (from, to) in [(0, 3), (3, 6)] {
            s = run(&s, GM, fields(from, to)).unwrap();
            for i in from..to {
                s = run(&s, A, update(10, &[(&format!("r{i}"), big.clone())])).unwrap();
            }
        }
        run(&s, GM, fields(0, 6)).unwrap()
    }

    #[test]
    fn visible_sheet_never_exceeds_the_limit() {
        let sheet = &views(&oversized(), B).characters[&id(10)].fields;
        let size = serde_json::to_vec(sheet).unwrap().len();
        assert!(size <= MAX_SHEET_BYTES, "{size}");
        assert_eq!(sheet.len(), 3);
    }

    #[test]
    fn oversized_sheet_can_still_shrink_but_not_grow() {
        let s = oversized();
        let smaller = run(&s, A, update(10, &[("r0", json!("a"))])).unwrap();
        assert_eq!(
            smaller.characters[&id(10)].fields["r0"],
            FieldValue::Text("a".into())
        );
        let name_only = update(10, &[]);
        assert!(run(&s, A, name_only).is_ok());
        let grown = run(
            &smaller,
            A,
            update(10, &[("r0", json!("a".repeat(20_000)))]),
        );
        assert_eq!(grown.unwrap_err(), ErrorCode::Full);
    }

    #[test]
    fn largest_possible_view_fits_in_a_message() {
        let wide = |n: usize| "\u{10348}".repeat(n);
        let list: Vec<_> = (0..120)
            .map(|i| json!({"id":format!("{i:03}{}", wide(97)),"category":"skills","label":wide(100),
                "type":"richtext","placeholder":wide(240),"formula":wide(500),"defaultValue":wide(2000)}))
            .collect();
        let mut s = run(
            &table(),
            GM,
            Command::SetTemplate {
                template: json!({ "fields": list }),
            },
        )
        .unwrap();
        let mut full = s.characters[&id(10)].clone();
        full.name = wide(100);
        full.controllers = (20..36).map(who).collect();
        for field in &s.template.fields {
            full.fields
                .insert(field.id.clone(), FieldValue::Text(wide(130)));
        }
        for n in 0..100 {
            s.characters.insert(
                id(n),
                Character {
                    id: id(n),
                    ..full.clone()
                },
            );
        }
        s.description = wide(1000);
        s.journal = wide(20_000);
        s.initiative.entries = (0..100)
            .map(|n| crate::initiative::Entry {
                id: id(n),
                token: Some(id(n)),
                name: wide(80),
                value: -9999,
            })
            .collect();
        for n in 20..35 {
            let note = crate::note::Note {
                content: wide(20_000),
                with_gm: true,
                with: [who(B)].into(),
            };
            s.notes.insert(who(n), note);
        }
        let mut roll = s.rolls[0].clone();
        roll.player_name = wide(80);
        roll.outcome.results = vec![100; 20];
        s.rolls = (0..200).map(|_| roll.clone()).collect();
        for n in 20..34 {
            s.members.insert(
                who(n),
                Member {
                    name: wide(80),
                    character: Some(id(1)),
                    chat_color: Some(10),
                },
            );
        }
        for n in 0..100 {
            let detail = |i: u8| crate::bestiary::Detail {
                id: i.to_string(),
                label: wide(80),
                value: wide(400),
            };
            let token = Token {
                id: id(n),
                x: 1.0,
                y: 1.0,
                color: wide(7),
                hidden: false,
                locked_by: Some(who(B)),
                vision: Some(45.0),
                kind: crate::pieces::TokenKind::Monster {
                    name: wide(100),
                    image: None,
                    revealed: (0..7).map(|i| format!("attribute:{i}")).collect(),
                    sheet: crate::bestiary::MonsterSheet {
                        attributes: (0..7).map(detail).collect(),
                        ..Default::default()
                    },
                },
            };
            s.tokens.insert(id(n), token);
        }
        let image = crate::map::ImageRef {
            hash: "a".repeat(64),
            width: 4096,
            height: 4096,
        };
        for n in 0..100 {
            let asset = Asset {
                id: id(n),
                name: wide(100),
                image: Some(image.clone()),
                kind: Default::default(),
                x: 99.123456789,
                y: 99.123456789,
                width: 59.123456789,
                rotation: -179.123456789,
                layer: 20,
                hidden: false,
                fog_affected: true,
                locked: true,
            };
            s.assets.insert(id(n), asset);
        }
        s.scene.image = Some(image);
        s.scene.revealed = (0..240)
            .map(|_| crate::map::Area {
                x: 99.123456789,
                y: 99.123456789,
                radius: 99.123456789,
            })
            .collect();
        s.scene.lights = (0..40)
            .map(|n| crate::map::Light {
                id: id(n),
                name: wide(80),
                x: 99.123456789,
                y: 99.123456789,
                bright: 44.123456789,
                dim: 44.123456789,
                intensity: 0.123456789,
                color: "#ffd27a".into(),
                enabled: true,
            })
            .collect();
        let view = views(&s, B);
        // as fichas vão cheias até perto do teto, senão o teste não mede o pior caso
        assert!(json_len(&view.characters[&id(0)].fields) > MAX_SHEET_BYTES - 1000);
        let bytes = encode(&Envelope::new(view.campaign, Body::View { view }));
        assert!(bytes.len() <= MAX_MESSAGE_BYTES, "{}", bytes.len());
    }

    #[test]
    fn patch_of_diff_equals_new_for_every_command() {
        let template = json!({"fields":[{"id":"x","category":"skills","label":"X","type":"text"}]});
        let steps: Vec<(u8, Command)> = vec![
            (
                GM,
                Command::RenameCampaign {
                    name: "Nova".into(),
                    description: "d".into(),
                },
            ),
            (
                GM,
                Command::AddMember {
                    player: who(4),
                    name: "Caio".into(),
                },
            ),
            (B, create(11, None)),
            (A, update(10, &[("legacy-level", json!(7))])),
            (
                GM,
                Command::LinkCharacter {
                    player: who(B),
                    character: Some(id(10)),
                },
            ),
            (A, d6()),
            (GM, Command::SetTemplate { template }),
            (
                GM,
                Command::ApplyPreset {
                    preset: "3det".into(),
                },
            ),
            (GM, Command::DeleteCharacter { id: id(11) }),
            (GM, Command::RemoveMember { player: who(4) }),
            (A, Command::Leave),
        ];
        let mut s = table();
        for (author, command) in steps {
            let next = run(&s, author, command.clone()).unwrap();
            let (old, new) = (views(&s, B), views(&next, B));
            assert_eq!(patch(&old, &diff(&old, &new)), Some(new), "{command:?}");
            s = next;
        }
        let next = run(&s, GM, Command::DeleteRoll { id: s.rolls[0].id }).unwrap();
        let (old, new) = (views(&s, B), views(&next, B));
        assert_eq!(patch(&old, &diff(&old, &new)), Some(new));
    }

    #[test]
    fn patch_keeps_roll_order_when_history_is_full() {
        let mut s = table();
        for _ in 0..205 {
            let next = run(&s, B, d6()).unwrap();
            let (old, new) = (views(&s, A), views(&next, A));
            assert_eq!(patch(&old, &diff(&old, &new)), Some(new));
            s = next;
        }
    }

    #[test]
    fn delta_carries_only_changes() {
        let s = table();
        let next = run(&s, A, update(10, &[("legacy-level", json!(7))])).unwrap();
        let d = diff(&views(&s, B), &views(&next, B));
        assert!(d.meta.is_none() && d.members.is_none() && d.template.is_none());
        assert_eq!((d.characters.set.len(), d.rolls_added.len()), (1, 0));
        assert!(d.characters.removed.is_empty() && d.rolls_removed.is_empty());
    }

    #[test]
    fn patch_refuses_wrong_base() {
        let s = table();
        let next = run(&s, B, d6()).unwrap();
        let (old, new) = (views(&s, B), views(&next, B));
        assert_eq!(patch(&new, &diff(&old, &new)), None);
    }
}
