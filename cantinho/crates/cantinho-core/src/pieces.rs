//! O que fica sobre o mapa: pinos e cenários, com quem pode mexer e quem pode ver.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    bestiary::MonsterSheet,
    error::ErrorCode,
    id::{Id, PlayerId},
    map::{position, sight, ImageRef},
    sheet::json_len,
    state::State,
    text::{clean_line, hex_color},
};

pub const MAX_TOKENS: usize = 100;
pub const MAX_ASSETS: usize = 100;
const MAX_TOKEN_SHEET_BYTES: usize = 16 * 1024;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TokenKind {
    /// Nome e quem controla vêm do personagem.
    Hero { character: Id },
    Monster {
        name: String,
        #[serde(default)]
        image: Option<ImageRef>,
        #[serde(default)]
        sheet: MonsterSheet,
        /// `level`, `health` ou `<lista>:<id>`.
        #[serde(default)]
        revealed: BTreeSet<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Token {
    pub id: Id,
    pub x: f64,
    pub y: f64,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub locked_by: Option<PlayerId>,
    #[serde(default)]
    pub vision: Option<f64>,
    pub kind: TokenKind,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AssetKind {
    #[default]
    Scenery,
    Loot,
    Trap,
    Other,
}

fn yes() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Asset {
    pub id: Id,
    pub name: String,
    #[serde(default)]
    pub image: Option<ImageRef>,
    #[serde(default)]
    pub kind: AssetKind,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    #[serde(default)]
    pub rotation: f64,
    #[serde(default)]
    pub layer: u8,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default = "yes")]
    pub fog_affected: bool,
    #[serde(default)]
    pub locked: bool,
}

impl Asset {
    pub fn normalized(&self) -> Asset {
        let name = clean_line(&self.name, 100);
        Asset {
            name: if name.is_empty() {
                "Asset sem nome".into()
            } else {
                name
            },
            image: ImageRef::checked(&self.image),
            x: position(self.x),
            y: position(self.y),
            width: self.width.clamp(2.0, 60.0),
            rotation: self.rotation.clamp(-180.0, 180.0),
            layer: self.layer.min(20),
            ..self.clone()
        }
    }
}

impl TokenKind {
    fn normalized(&self) -> Result<TokenKind, ErrorCode> {
        let TokenKind::Monster {
            name,
            image,
            sheet,
            revealed,
        } = self
        else {
            return Ok(self.clone());
        };
        let name = clean_line(name, 100);
        let sheet = sheet.normalized();
        if json_len(&sheet) > MAX_TOKEN_SHEET_BYTES {
            return Err(ErrorCode::Full);
        }
        let known = sheet.keys();
        Ok(TokenKind::Monster {
            name: if name.is_empty() {
                "Criatura".into()
            } else {
                name
            },
            image: ImageRef::checked(image),
            revealed: revealed.intersection(&known).cloned().collect(),
            sheet,
        })
    }
}

impl Token {
    pub fn normalized(&self) -> Result<Token, ErrorCode> {
        Ok(Token {
            x: position(self.x),
            y: position(self.y),
            color: hex_color(&self.color, "#8b73d8"),
            vision: self.vision.map(sight),
            kind: self.kind.normalized()?,
            ..self.clone()
        })
    }

    /// Como um jogador recebe o pino: da criatura, só o revelado.
    fn public(&self) -> Token {
        let mut token = self.clone();
        if let TokenKind::Monster {
            sheet, revealed, ..
        } = &mut token.kind
        {
            *sheet = sheet.public(revealed);
        }
        token
    }
}

/// O pino é de um personagem que é de `who` ou que `who` controla.
fn controls(state: &State, who: PlayerId, token: &Token) -> bool {
    match &token.kind {
        TokenKind::Hero { character } => state
            .characters
            .get(character)
            .is_some_and(|c| c.owner == who || c.controllers.contains(&who)),
        TokenKind::Monster { .. } => false,
    }
}

/// Um herói sai de cena quando todos que o controlam saíram.
fn in_scene(state: &State, token: &Token) -> bool {
    let TokenKind::Hero { character } = &token.kind else {
        return true;
    };
    state.characters.get(character).is_none_or(|c| {
        if c.controllers.is_empty() {
            !state.scene.excluded.contains(&c.owner)
        } else {
            !c.controllers.is_subset(&state.scene.excluded)
        }
    })
}

pub fn visible_tokens(state: &State, who: PlayerId) -> BTreeMap<Id, Token> {
    if who == state.gm {
        return state.tokens.clone();
    }
    if state.scene.excluded.contains(&who) {
        return BTreeMap::new();
    }
    state
        .tokens
        .iter()
        .filter(|(_, token)| !token.hidden && in_scene(state, token))
        .map(|(&id, token)| (id, token.public()))
        .collect()
}

pub fn visible_assets(state: &State, who: PlayerId) -> BTreeMap<Id, Asset> {
    let gm = who == state.gm;
    if !gm && state.scene.excluded.contains(&who) {
        return BTreeMap::new();
    }
    state
        .assets
        .iter()
        .filter(|(_, asset)| gm || !asset.hidden)
        .map(|(&id, asset)| (id, asset.clone()))
        .collect()
}

/// O pino que `who` quer mexer, se ele pode.
fn handled(state: &State, who: PlayerId, id: Id) -> Result<&Token, ErrorCode> {
    let token = state.tokens.get(&id).ok_or(ErrorCode::NotFound)?;
    if who == state.gm {
        return Ok(token);
    }
    // um pino oculto nem existe para o jogador
    if token.hidden {
        return Err(ErrorCode::NotFound);
    }
    if state.scene.excluded.contains(&who) || !controls(state, who, token) {
        return Err(ErrorCode::Forbidden);
    }
    Ok(token)
}

/// Prende a posição de um jogador aos limites da cena.
fn bounded(state: &State, who: PlayerId, x: f64, y: f64) -> (f64, f64) {
    let bounds = state.scene.bounds;
    if who == state.gm || !bounds.enabled {
        return (position(x), position(y));
    }
    (
        x.clamp(bounds.left, bounds.right),
        y.clamp(bounds.top, bounds.bottom),
    )
}

pub fn save_token(state: &mut State, who: PlayerId, token: &Token) -> Result<(), ErrorCode> {
    let gm = who == state.gm;
    let existing = state.tokens.get(&token.id);
    let mut token = token.normalized()?;
    if !gm {
        let allowed = existing.is_none()
            && !state.scene.excluded.contains(&who)
            && controls(state, who, &token);
        if !allowed {
            return Err(ErrorCode::Forbidden);
        }
        token.hidden = false;
        token.vision = None;
        (token.x, token.y) = bounded(state, who, token.x, token.y);
    }
    // a trava só muda por `lock_token`
    token.locked_by = existing.and_then(|t| t.locked_by);
    if let TokenKind::Hero { character } = token.kind {
        if !state.characters.contains_key(&character) {
            return Err(ErrorCode::NotFound);
        }
        let taken = state
            .tokens
            .values()
            .any(|t| t.id != token.id && t.kind == token.kind);
        if taken {
            return Err(ErrorCode::Invalid);
        }
    }
    if existing.is_none() && state.tokens.len() >= MAX_TOKENS {
        return Err(ErrorCode::Full);
    }
    state.tokens.insert(token.id, token);
    Ok(())
}

pub fn move_token(
    state: &mut State,
    who: PlayerId,
    id: Id,
    x: f64,
    y: f64,
) -> Result<(), ErrorCode> {
    let token = handled(state, who, id)?;
    if who != state.gm && token.locked_by.is_some() {
        return Err(ErrorCode::Forbidden);
    }
    let (x, y) = bounded(state, who, x, y);
    if let Some(token) = state.tokens.get_mut(&id) {
        (token.x, token.y) = (x, y);
    }
    Ok(())
}

pub fn lock_token(state: &mut State, who: PlayerId, id: Id, locked: bool) -> Result<(), ErrorCode> {
    let holder = handled(state, who, id)?.locked_by;
    if who != state.gm && holder.is_some_and(|holder| holder != who) {
        return Err(ErrorCode::Forbidden);
    }
    if let Some(token) = state.tokens.get_mut(&id) {
        token.locked_by = locked.then_some(who);
    }
    Ok(())
}

pub fn delete_token(state: &mut State, who: PlayerId, id: Id) -> Result<(), ErrorCode> {
    let token = handled(state, who, id)?;
    // quem divide o personagem move o pino, mas não o tira dos outros
    if who != state.gm && !may_remove(state, who, token) {
        return Err(ErrorCode::Forbidden);
    }
    remove_tokens(state, |token| token.id == id);
    Ok(())
}

fn may_remove(state: &State, who: PlayerId, token: &Token) -> bool {
    let TokenKind::Hero { character } = &token.kind else {
        return false;
    };
    state
        .characters
        .get(character)
        .is_some_and(|c| c.owner == who || c.controllers.iter().eq([&who]))
}

/// Tira pinos e, junto, os turnos deles: um turno sem pino denunciaria os que só foram ocultos.
pub fn remove_tokens(state: &mut State, gone: impl Fn(&Token) -> bool) {
    let ids: BTreeSet<Id> = state
        .tokens
        .values()
        .filter(|token| gone(token))
        .map(|token| token.id)
        .collect();
    state.tokens.retain(|id, _| !ids.contains(id));
    let initiative = &mut state.initiative;
    initiative
        .entries
        .retain(|entry| entry.token.is_none_or(|id| !ids.contains(&id)));
    initiative.active = initiative
        .active
        .filter(|id| initiative.entries.iter().any(|e| e.id == *id));
}
