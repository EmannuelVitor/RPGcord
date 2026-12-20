//! Comandos e permissões.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    bestiary::{Creature, Npc, MAX_CREATURES, MAX_NPCS},
    dice::{self, RollMode, RollSpec},
    env::Env,
    error::ErrorCode,
    id::{Id, PlayerId},
    initiative::{Entry, Initiative},
    map::ImageRef,
    map::Scene,
    note::{Note, MAX_NOTE_SEQ},
    pieces::{self, Asset, Token, TokenKind, MAX_ASSETS},
    presets::template_from_preset,
    sheet::{clean_value, fitted_fields, json_len, normalize_template, Template, MAX_SHEET_BYTES},
    state::{
        campaign_texts, required_name, Character, Member, Message, Music, Roll, State, CHAT_COLORS,
        GM_CHAT_COLOR, MAX_CHARACTERS, MAX_CHAT, MAX_CHAT_CHARS, MAX_MEMBERS, MAX_ROLLS,
    },
    text::clean_text,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    RenameCampaign {
        name: String,
        description: String,
    },
    AddMember {
        player: PlayerId,
        name: String,
    },
    RemoveMember {
        player: PlayerId,
    },
    Leave,
    SetTemplate {
        template: Value,
    },
    ApplyPreset {
        preset: String,
    },
    CreateCharacter {
        id: Id,
        owner: Option<PlayerId>,
        name: String,
        fields: BTreeMap<String, Value>,
    },
    UpdateCharacter {
        id: Id,
        name: Option<String>,
        fields: BTreeMap<String, Value>,
    },
    DeleteCharacter {
        id: Id,
    },
    SetPortrait {
        id: Id,
        image: Option<ImageRef>,
    },
    LinkCharacter {
        player: PlayerId,
        character: Option<Id>,
    },
    Roll {
        spec: RollSpec,
    },
    DeleteRoll {
        id: Id,
    },
    SetChatColor {
        color: u8,
    },
    Say {
        text: String,
        to: Option<PlayerId>,
        image: Option<ImageRef>,
        #[serde(default)]
        spoiler: bool,
    },
    /// A cena inteira: névoa, luzes, limites e quem está fora.
    SetScene {
        scene: Box<Scene>,
    },
    SaveToken {
        token: Box<Token>,
    },
    MoveToken {
        id: Id,
        x: f64,
        y: f64,
    },
    LockToken {
        id: Id,
        locked: bool,
    },
    DeleteToken {
        id: Id,
    },
    SaveAsset {
        asset: Box<Asset>,
    },
    DeleteAsset {
        id: Id,
    },
    SetJournal {
        content: String,
    },
    SetMusic {
        video: String,
        playing: bool,
    },
    SetInitiative {
        initiative: Initiative,
    },
    AdvanceInitiative {
        forward: bool,
    },
    /// Um d20 para cada pino; o combate começa de novo.
    RollInitiative,
    SaveCreature {
        creature: Creature,
    },
    DeleteCreature {
        id: Id,
    },
    SaveNpc {
        npc: Npc,
    },
    DeleteNpc {
        id: Id,
    },
    /// Enviado por `save_note`; não é um comando das telas.
    PublishNote {
        seq: u64,
        content: String,
        with_gm: bool,
        with: BTreeSet<PlayerId>,
    },
}

/// Grava só os campos do modelo atual com valor válido; o resto é ignorado.
/// O tamanho conta apenas o que o modelo atual mostra. Uma ficha que uma troca de modelo
/// deixou acima do teto ainda aceita edições que não a aumentem.
pub(crate) fn write_fields(
    character: &mut Character,
    template: &Template,
    changes: &BTreeMap<String, Value>,
) -> Result<(), ErrorCode> {
    let before = json_len(&fitted_fields(template, &character.fields));
    for field in &template.fields {
        if let Some(value) = changes
            .get(&field.id)
            .and_then(|raw| clean_value(field, raw))
        {
            character.fields.insert(field.id.clone(), value);
        }
    }
    let size = json_len(&fitted_fields(template, &character.fields));
    if size > MAX_SHEET_BYTES && size > before {
        return Err(ErrorCode::Full);
    }
    Ok(())
}

fn remove_member(state: &mut State, player: PlayerId) -> Result<(), ErrorCode> {
    state.members.remove(&player).ok_or(ErrorCode::NotFound)?;
    for character in state.characters.values_mut() {
        character.controllers.remove(&player);
    }
    state.scene.excluded.remove(&player);
    for token in state.tokens.values_mut() {
        if token.locked_by == Some(player) {
            token.locked_by = None;
        }
    }
    state.notes.remove(&player);
    for note in state.notes.values_mut() {
        note.with.remove(&player);
    }
    state.notes.retain(|_, note| note.is_shared());
    Ok(())
}

fn rolled_initiative(state: &State, env: &mut Env) -> Result<Initiative, ErrorCode> {
    let d20 = RollSpec {
        sides: 20,
        quantity: 1,
        modifier: 0,
        mode: RollMode::Sum,
    };
    let mut entries = Vec::new();
    for token in state.tokens.values() {
        let name = match &token.kind {
            TokenKind::Monster { name, .. } => Some(name),
            TokenKind::Hero { character } => state.characters.get(character).map(|c| &c.name),
        };
        entries.push(Entry {
            id: Id::random(env.entropy),
            token: Some(token.id),
            name: name.cloned().unwrap_or_default(),
            // um d20 não passa de 20
            value: dice::roll(&d20, env.entropy)?.1.value as i32,
        });
    }
    let rolled = Initiative {
        entries,
        ..Initiative::default()
    };
    Ok(rolled.normalized().advanced(true))
}

/// Aplica um comando de `author`. Devolve o estado novo; em caso de erro nada muda.
pub fn apply(
    state: &State,
    author: PlayerId,
    command: &Command,
    env: &mut Env,
) -> Result<State, ErrorCode> {
    let author_name = match state.members.get(&author) {
        Some(member) => member.name.clone(),
        None => return Err(ErrorCode::NotMember),
    };
    let is_gm = author == state.gm;
    let allow = |ok: bool| ok.then_some(()).ok_or(ErrorCode::Forbidden);
    let mut next = state.clone();

    match command {
        Command::RenameCampaign { name, description } => {
            allow(is_gm)?;
            (next.name, next.description) = campaign_texts(name, description)?;
        }
        Command::AddMember { player, name } => {
            allow(is_gm)?;
            if next.members.contains_key(player) {
                return Err(ErrorCode::Invalid);
            }
            if next.members.len() >= MAX_MEMBERS {
                return Err(ErrorCode::Full);
            }
            let member = Member {
                name: required_name(name, 80)?,
                character: None,
                chat_color: None,
            };
            next.members.insert(*player, member);
            next.assign_chat_colors();
        }
        Command::RemoveMember { player } => {
            allow(is_gm)?;
            if *player == state.gm {
                return Err(ErrorCode::Invalid);
            }
            remove_member(&mut next, *player)?;
        }
        Command::Leave => {
            allow(!is_gm)?;
            remove_member(&mut next, author)?;
        }
        Command::SetTemplate { template } => {
            allow(is_gm)?;
            let mut template = normalize_template(template)?;
            template.version = state.template.version.saturating_add(1);
            next.template = template;
        }
        Command::ApplyPreset { preset } => {
            allow(is_gm)?;
            next.template = template_from_preset(preset, state.template.version.saturating_add(1))
                .ok_or(ErrorCode::NotFound)?;
        }
        Command::CreateCharacter {
            id,
            owner,
            name,
            fields,
        } => {
            let owner = owner.unwrap_or(author);
            if !is_gm {
                allow(owner == author)?;
                if next.characters.values().any(|c| c.owner == author) {
                    return Err(ErrorCode::Full);
                }
            }
            if !next.members.contains_key(&owner) {
                return Err(ErrorCode::NotFound);
            }
            if next.characters.contains_key(id) {
                return Err(ErrorCode::Invalid);
            }
            if next.characters.len() >= MAX_CHARACTERS {
                return Err(ErrorCode::Full);
            }
            let mut character = Character::new(*id, owner, name);
            write_fields(&mut character, &next.template, fields)?;
            next.characters.insert(*id, character);
            if let Some(member) = next.members.get_mut(&owner) {
                member.character.get_or_insert(*id);
            }
        }
        Command::UpdateCharacter { id, name, fields } => {
            let character = next.characters.get_mut(id).ok_or(ErrorCode::NotFound)?;
            allow(is_gm || character.controllers.contains(&author))?;
            if let Some(name) = name {
                character.rename(name);
            }
            write_fields(character, &next.template, fields)?;
        }
        Command::SetPortrait { id, image } => {
            let character = next.characters.get_mut(id).ok_or(ErrorCode::NotFound)?;
            allow(is_gm || character.controllers.contains(&author))?;
            character.image = ImageRef::checked(image);
        }
        Command::DeleteCharacter { id } => {
            let character = next.characters.get(id).ok_or(ErrorCode::NotFound)?;
            allow(is_gm || character.owner == author)?;
            next.characters.remove(id);
            pieces::remove_tokens(&mut next, |token| {
                token.kind == TokenKind::Hero { character: *id }
            });
            for member in next.members.values_mut() {
                if member.character == Some(*id) {
                    member.character = None;
                }
            }
        }
        Command::LinkCharacter { player, character } => {
            allow(is_gm || *player == author)?;
            let member = next.members.get_mut(player).ok_or(ErrorCode::NotFound)?;
            if let Some(id) = character {
                let target = next.characters.get(id).ok_or(ErrorCode::NotFound)?;
                allow(is_gm || target.owner == author || target.controllers.contains(&author))?;
            }
            let previous = std::mem::replace(&mut member.character, *character);
            if previous != *character {
                if let Some(old) = previous.and_then(|id| next.characters.get_mut(&id)) {
                    old.controllers.remove(player);
                }
            }
            if let Some(new) = character.and_then(|id| next.characters.get_mut(&id)) {
                new.controllers.insert(*player);
            }
        }
        Command::Roll { spec } => {
            let (spec, outcome) = dice::roll(spec, env.entropy)?;
            next.rolls.push_back(Roll {
                id: Id::random(env.entropy),
                player: author,
                player_name: author_name,
                spec,
                outcome,
                created_at: env.now_ms,
            });
            while next.rolls.len() > MAX_ROLLS {
                next.rolls.pop_front();
            }
        }
        Command::SetChatColor { color } => {
            if *color >= CHAT_COLORS
                || (*color == GM_CHAT_COLOR && !is_gm)
                || state
                    .members
                    .iter()
                    .any(|(&who, m)| who != author && m.chat_color == Some(*color))
            {
                return Err(ErrorCode::Invalid);
            }
            let member = next.members.get_mut(&author).ok_or(ErrorCode::NotMember)?;
            member.chat_color = Some(*color);
        }
        Command::Say {
            text,
            to,
            image,
            spoiler,
        } => {
            let text = clean_text(text, MAX_CHAT_CHARS);
            let image = ImageRef::checked(image);
            let nobody = to.is_some_and(|to| to == author || !next.members.contains_key(&to));
            if nobody || (text.trim().is_empty() && image.is_none()) {
                return Err(ErrorCode::Invalid);
            }
            next.chat.push_back(Message {
                id: Id::random(env.entropy),
                from: author,
                from_name: author_name,
                to: *to,
                text: text.trim().into(),
                image,
                spoiler: *spoiler,
                created_at: env.now_ms,
            });
            while next.chat.len() > MAX_CHAT {
                next.chat.pop_front();
            }
        }
        Command::DeleteRoll { id } => {
            allow(is_gm)?;
            let index = next
                .rolls
                .iter()
                .position(|roll| roll.id == *id)
                .ok_or(ErrorCode::NotFound)?;
            next.rolls.remove(index);
        }
        Command::SetScene { scene } => {
            allow(is_gm)?;
            next.scene = scene.normalized(&next.members);
        }
        Command::SaveToken { token } => pieces::save_token(&mut next, author, token)?,
        Command::MoveToken { id, x, y } => pieces::move_token(&mut next, author, *id, *x, *y)?,
        Command::LockToken { id, locked } => pieces::lock_token(&mut next, author, *id, *locked)?,
        Command::DeleteToken { id } => pieces::delete_token(&mut next, author, *id)?,
        Command::SaveAsset { asset } => {
            allow(is_gm)?;
            if !next.assets.contains_key(&asset.id) && next.assets.len() >= MAX_ASSETS {
                return Err(ErrorCode::Full);
            }
            next.assets.insert(asset.id, asset.normalized());
        }
        Command::DeleteAsset { id } => {
            allow(is_gm)?;
            next.assets.remove(id).ok_or(ErrorCode::NotFound)?;
        }
        Command::SetJournal { content } => {
            allow(is_gm)?;
            next.journal = clean_text(content, 20_000);
        }
        Command::SetMusic { video, playing } => {
            allow(is_gm)?;
            if !video.is_empty() && !Music::valid_video(video) {
                return Err(ErrorCode::Invalid);
            }
            next.music = state.music.set(video, *playing, env.now_ms);
        }
        Command::SetInitiative { initiative } => {
            allow(is_gm)?;
            next.initiative = state.initiative.replaced_by(initiative);
        }
        Command::AdvanceInitiative { forward } => {
            allow(is_gm)?;
            next.initiative = next.initiative.advanced(*forward);
        }
        Command::RollInitiative => {
            allow(is_gm)?;
            next.initiative = rolled_initiative(state, env)?;
        }
        Command::SaveCreature { creature } => {
            allow(is_gm)?;
            if !next.creatures.contains_key(&creature.id) && next.creatures.len() >= MAX_CREATURES {
                return Err(ErrorCode::Full);
            }
            next.creatures.insert(creature.id, creature.normalized());
        }
        Command::DeleteCreature { id } => {
            allow(is_gm)?;
            next.creatures.remove(id).ok_or(ErrorCode::NotFound)?;
        }
        Command::SaveNpc { npc } => {
            allow(is_gm)?;
            let created = match next.npcs.get(&npc.id) {
                Some(existing) => existing.created_at,
                None if next.npcs.len() >= MAX_NPCS => return Err(ErrorCode::Full),
                None => env.now_ms,
            };
            next.npcs
                .insert(npc.id, npc.normalized(created, env.now_ms));
        }
        Command::DeleteNpc { id } => {
            allow(is_gm)?;
            next.npcs.remove(id).ok_or(ErrorCode::NotFound)?;
        }
        Command::PublishNote {
            seq,
            content,
            with_gm,
            with,
        } => {
            if *seq > MAX_NOTE_SEQ {
                return Err(ErrorCode::Invalid);
            }
            // uma publicação atrasada não desfaz a que veio depois dela
            if *seq > next.note_seq.get(&author).copied().unwrap_or(0) {
                next.note_seq.insert(author, *seq);
                let mut note = Note {
                    content: content.clone(),
                    with_gm: *with_gm && !is_gm,
                    with: with
                        .iter()
                        .filter(|p| **p != author && next.members.contains_key(p))
                        .copied()
                        .collect(),
                };
                note = note.cleaned();
                if note.is_shared() {
                    next.notes.insert(author, note);
                } else {
                    next.notes.remove(&author);
                }
            }
        }
    }

    next.revision += 1;
    Ok(next)
}

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::BTreeMap;

    use serde_json::{json, Value};

    use super::*;
    use crate::env::FixedEntropy;
    use crate::error::ErrorCode::{self, *};
    use crate::sheet::FieldValue;

    pub fn who(n: u8) -> PlayerId {
        PlayerId::from_bytes([n; 32])
    }
    pub fn id(n: u8) -> Id {
        Id::parse(&format!("{n:032x}")).unwrap()
    }
    pub const GM: u8 = 1;
    pub const A: u8 = 2;
    pub const B: u8 = 3;
    pub const STRANGER: u8 = 9;

    pub fn run(state: &State, author: u8, command: Command) -> Result<State, ErrorCode> {
        let mut entropy = FixedEntropy(state.revision as u8);
        let mut env = Env {
            now_ms: 1000,
            entropy: &mut entropy,
        };
        apply(state, who(author), &command, &mut env)
    }

    pub fn fields(pairs: &[(&str, Value)]) -> BTreeMap<String, Value> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect()
    }

    pub fn create(n: u8, owner: Option<u8>) -> Command {
        Command::CreateCharacter {
            id: id(n),
            owner: owner.map(who),
            name: format!("P{n}"),
            fields: BTreeMap::new(),
        }
    }

    pub fn update(n: u8, pairs: &[(&str, Value)]) -> Command {
        Command::UpdateCharacter {
            id: id(n),
            name: None,
            fields: fields(pairs),
        }
    }

    pub fn d6() -> Command {
        Command::Roll {
            spec: RollSpec {
                sides: 6,
                quantity: 1,
                modifier: 0,
                mode: RollMode::Sum,
            },
        }
    }

    /// Mestre, A (dono do personagem 10) e B, com uma rolagem de B.
    pub fn table() -> State {
        let mut s = State::new(id(100), who(GM), "Mestre", "Mesa", "").unwrap();
        for (player, name) in [(A, "Ana"), (B, "Beto")] {
            s = run(
                &s,
                GM,
                Command::AddMember {
                    player: who(player),
                    name: name.into(),
                },
            )
            .unwrap();
        }
        s = run(&s, A, create(10, None)).unwrap();
        run(&s, B, d6()).unwrap()
    }

    #[test]
    fn permission_table() {
        let s = table();
        let roll = s.rolls[0].id;
        let template = json!({"fields":[{"id":"x","category":"skills","label":"X","type":"text"}]});
        // comando, resultado para mestre, A, B e um estranho
        let cases: Vec<(Command, [Option<ErrorCode>; 4])> = vec![
            (
                Command::RenameCampaign {
                    name: "Nova".into(),
                    description: String::new(),
                },
                [None, Some(Forbidden), Some(Forbidden), Some(NotMember)],
            ),
            (
                Command::AddMember {
                    player: who(4),
                    name: "Caio".into(),
                },
                [None, Some(Forbidden), Some(Forbidden), Some(NotMember)],
            ),
            (
                Command::RemoveMember { player: who(B) },
                [None, Some(Forbidden), Some(Forbidden), Some(NotMember)],
            ),
            (
                Command::Leave,
                [Some(Forbidden), None, None, Some(NotMember)],
            ),
            (
                Command::SetTemplate { template },
                [None, Some(Forbidden), Some(Forbidden), Some(NotMember)],
            ),
            (
                Command::ApplyPreset {
                    preset: "dnd-5e".into(),
                },
                [None, Some(Forbidden), Some(Forbidden), Some(NotMember)],
            ),
            (create(11, None), [None, Some(Full), None, Some(NotMember)]),
            (
                create(11, Some(B)),
                [None, Some(Forbidden), None, Some(NotMember)],
            ),
            (
                update(10, &[]),
                [None, None, Some(Forbidden), Some(NotMember)],
            ),
            (
                Command::DeleteCharacter { id: id(10) },
                [None, None, Some(Forbidden), Some(NotMember)],
            ),
            (
                Command::LinkCharacter {
                    player: who(A),
                    character: None,
                },
                [None, None, Some(Forbidden), Some(NotMember)],
            ),
            (d6(), [None, None, None, Some(NotMember)]),
            (
                Command::DeleteRoll { id: roll },
                [None, Some(Forbidden), Some(Forbidden), Some(NotMember)],
            ),
        ];
        for (command, expected) in cases {
            for (author, want) in [GM, A, B, STRANGER].into_iter().zip(expected) {
                let got = run(&s, author, command.clone());
                assert_eq!(
                    got.as_ref().err().copied(),
                    want,
                    "{command:?} por {author}"
                );
                if let Ok(next) = got {
                    assert_eq!(next.revision, s.revision + 1);
                }
            }
        }
    }

    #[test]
    fn invalid_inputs_are_refused() {
        let s = table();
        let cases = [
            (
                Command::RenameCampaign {
                    name: " \u{202E} ".into(),
                    description: String::new(),
                },
                Invalid,
            ),
            (
                Command::AddMember {
                    player: who(A),
                    name: "Ana".into(),
                },
                Invalid,
            ),
            (
                Command::AddMember {
                    player: who(4),
                    name: "".into(),
                },
                Invalid,
            ),
            (Command::RemoveMember { player: who(GM) }, Invalid),
            (Command::RemoveMember { player: who(7) }, NotFound),
            (Command::ApplyPreset { preset: "x".into() }, NotFound),
            (
                Command::SetTemplate {
                    template: json!({}),
                },
                Invalid,
            ),
            (create(10, None), Invalid),
            (create(12, Some(7)), NotFound),
            (update(99, &[]), NotFound),
            (
                Command::LinkCharacter {
                    player: who(7),
                    character: None,
                },
                NotFound,
            ),
            (
                Command::LinkCharacter {
                    player: who(A),
                    character: Some(id(99)),
                },
                NotFound,
            ),
            (Command::DeleteRoll { id: id(99) }, NotFound),
        ];
        for (command, want) in cases {
            assert_eq!(
                run(&s, GM, command.clone()).unwrap_err(),
                want,
                "{command:?}"
            );
        }
    }

    #[test]
    fn failed_command_leaves_state_untouched() {
        let s = table();
        let before = s.clone();
        assert!(run(&s, B, update(10, &[("legacy-level", json!(2))])).is_err());
        assert_eq!(s, before);
    }

    #[test]
    fn member_limit_is_16() {
        let mut s = State::new(id(100), who(GM), "Mestre", "Mesa", "").unwrap();
        for n in 20..35 {
            s = run(
                &s,
                GM,
                Command::AddMember {
                    player: who(n),
                    name: "x".into(),
                },
            )
            .unwrap();
        }
        assert_eq!(s.members.len(), 16);
        let extra = Command::AddMember {
            player: who(40),
            name: "x".into(),
        };
        assert_eq!(run(&s, GM, extra).unwrap_err(), Full);
    }

    #[test]
    fn character_limit_is_100() {
        let mut s = table();
        for n in 101..200 {
            s = run(&s, GM, create(n, None)).unwrap();
        }
        assert_eq!(s.characters.len(), 100);
        assert_eq!(run(&s, GM, create(201, None)).unwrap_err(), Full);
    }

    #[test]
    fn created_character_is_linked_and_controlled_by_owner() {
        let s = table();
        assert_eq!(s.members[&who(A)].character, Some(id(10)));
        assert!(s.characters[&id(10)].controllers.contains(&who(A)));
    }

    #[test]
    fn removed_member_loses_control_but_character_stays() {
        let s = run(&table(), GM, Command::RemoveMember { player: who(A) }).unwrap();
        assert!(!s.members.contains_key(&who(A)));
        assert!(s.characters[&id(10)].controllers.is_empty());
        assert_eq!(s.characters[&id(10)].owner, who(A));
    }

    #[test]
    fn player_cannot_link_to_foreign_character() {
        let command = Command::LinkCharacter {
            player: who(B),
            character: Some(id(10)),
        };
        assert_eq!(run(&table(), B, command).unwrap_err(), Forbidden);
    }

    #[test]
    fn relinking_moves_control_and_deleting_clears_links() {
        let mut s = run(&table(), GM, create(11, None)).unwrap();
        s = run(
            &s,
            GM,
            Command::LinkCharacter {
                player: who(A),
                character: Some(id(11)),
            },
        )
        .unwrap();
        assert!(!s.characters[&id(10)].controllers.contains(&who(A)));
        assert!(s.characters[&id(11)].controllers.contains(&who(A)));
        s = run(&s, GM, Command::DeleteCharacter { id: id(11) }).unwrap();
        assert_eq!(s.members[&who(A)].character, None);
    }

    #[test]
    fn roll_history_keeps_200() {
        let mut s = State::new(id(100), who(GM), "Mestre", "Mesa", "").unwrap();
        let mut sixth = None;
        for n in 0..205u16 {
            let mut entropy = FixedEntropy(n as u8);
            let mut env = Env {
                now_ms: u64::from(n),
                entropy: &mut entropy,
            };
            s = apply(&s, who(GM), &d6(), &mut env).unwrap();
            if n == 5 {
                sixth = s.rolls.back().map(|r| r.created_at);
            }
        }
        assert_eq!(s.rolls.len(), 200);
        assert_eq!(s.rolls.front().map(|r| r.created_at), sixth);
        assert_eq!(s.rolls[0].player_name, "Mestre");
    }

    #[test]
    fn updating_one_field_keeps_others() {
        let mut s = table();
        s = run(
            &s,
            A,
            update(
                10,
                &[
                    ("legacy-level", json!(2)),
                    ("legacy-ancestry", json!("Elfo")),
                ],
            ),
        )
        .unwrap();
        s = run(&s, A, update(10, &[("legacy-level", json!(3))])).unwrap();
        let sheet = &s.characters[&id(10)].fields;
        assert_eq!(sheet["legacy-level"], FieldValue::Number(3.0));
        assert_eq!(sheet["legacy-ancestry"], FieldValue::Text("Elfo".into()));
    }

    #[test]
    fn stale_sheet_edit_applies_surviving_fields() {
        let mut s = run(&table(), A, update(10, &[("legacy-level", json!(2))])).unwrap();
        let template = json!({"fields":[{"id":"x","category":"skills","label":"X","type":"text"}]});
        s = run(&s, GM, Command::SetTemplate { template }).unwrap();
        assert_eq!(s.template.version, 2);
        s = run(
            &s,
            A,
            update(10, &[("legacy-level", json!(9)), ("x", json!("ok"))]),
        )
        .unwrap();
        let sheet = &s.characters[&id(10)].fields;
        assert_eq!(sheet["x"], FieldValue::Text("ok".into()));
        assert_eq!(sheet["legacy-level"], FieldValue::Number(2.0));
    }

    #[test]
    fn oversize_sheet_is_full() {
        let list: Vec<_> = (0..5)
            .map(
                |i| json!({"id":format!("r{i}"),"category":"skills","label":"x","type":"richtext"}),
            )
            .collect();
        let mut s = run(
            &table(),
            GM,
            Command::SetTemplate {
                template: json!({ "fields": list }),
            },
        )
        .unwrap();
        let big = json!("a".repeat(20_000));
        for i in 0..3 {
            s = run(&s, A, update(10, &[(&format!("r{i}"), big.clone())])).unwrap();
        }
        assert_eq!(run(&s, A, update(10, &[("r3", big)])).unwrap_err(), Full);
        // trocar o modelo libera o espaço dos campos que sumiram
        let one = json!({"fields":[{"id":"r4","category":"skills","label":"x","type":"richtext"}]});
        s = run(&s, GM, Command::SetTemplate { template: one }).unwrap();
        assert!(run(&s, A, update(10, &[("r4", json!("a".repeat(20_000)))])).is_ok());
    }

    fn entry(n: u8) -> crate::initiative::Entry {
        crate::initiative::Entry {
            id: id(n),
            token: None,
            name: format!("E{n}"),
            value: 100 - i32::from(n),
        }
    }

    fn order(s: &State, entries: &[u8], active: u8) -> State {
        let initiative = Initiative {
            entries: entries.iter().map(|&n| entry(n)).collect(),
            active: Some(id(active)),
            round: 2,
            running: true,
        };
        run(s, GM, Command::SetInitiative { initiative }).unwrap()
    }

    #[test]
    fn removing_the_active_entry_passes_the_turn_on() {
        let s = order(&table(), &[1, 2, 3], 2);
        assert_eq!(order(&s, &[1, 3], 2).initiative.active, Some(id(3)));
        // o último passa para o primeiro
        let s = order(&table(), &[1, 2, 3], 3);
        assert_eq!(order(&s, &[1, 2], 3).initiative.active, Some(id(1)));
        assert_eq!(order(&s, &[], 3).initiative.active, None);
    }

    #[test]
    fn the_master_rolls_for_every_token() {
        let token = crate::pieces::Token {
            id: id(50),
            x: 1.0,
            y: 1.0,
            color: String::new(),
            hidden: true,
            locked_by: None,
            vision: None,
            kind: TokenKind::Hero { character: id(10) },
        };
        let save = Command::SaveToken {
            token: Box::new(token),
        };
        let s = run(&table(), GM, save).unwrap();
        assert_eq!(run(&s, A, Command::RollInitiative).unwrap_err(), Forbidden);
        let rolled = run(&s, GM, Command::RollInitiative).unwrap().initiative;
        let first = &rolled.entries[0];
        assert_eq!((first.token, first.name.as_str()), (Some(id(50)), "P10"));
        assert!((1..=20).contains(&first.value));
        assert_eq!(
            (rolled.active, rolled.round, rolled.running),
            (Some(first.id), 1, true)
        );
    }

    #[test]
    fn command_wire_format_is_tagged() {
        assert_eq!(
            serde_json::to_value(Command::Leave).unwrap(),
            json!({"type":"leave"})
        );
    }
}
