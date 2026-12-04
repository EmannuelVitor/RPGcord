//! O mapa: a cena ativa e as imagens. Posições são porcentagens do mapa, de 0 a 100.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    id::{Id, PlayerId},
    state::Member,
    text::{clean_line, hex_color},
};

const MAX_LIGHTS: usize = 40;
const MAX_AREAS: usize = 240;
pub const MAX_IMAGE_BYTES: usize = 3 * 1024 * 1024;
pub const MAX_IMAGE_SIDE: u16 = 4096;

/// Referência a uma imagem, guardada à parte pelo conteúdo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageRef {
    /// SHA-256 em hexadecimal.
    pub hash: String,
    pub width: u16,
    pub height: u16,
}

impl ImageRef {
    pub fn side_fits(side: u16) -> bool {
        (1..=MAX_IMAGE_SIDE).contains(&side)
    }

    /// Descarta o que não pode ser uma imagem das nossas.
    pub fn checked(image: &Option<ImageRef>) -> Option<ImageRef> {
        image.clone().filter(|i| {
            i.hash.len() == 64
                && i.hash
                    .bytes()
                    .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
                && Self::side_fits(i.width)
                && Self::side_fits(i.height)
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Fit {
    #[default]
    Contain,
    Cover,
    Stretch,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Vision {
    #[default]
    Shared,
    Individual,
}

/// Limite de movimento dos jogadores.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bounds {
    pub enabled: bool,
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

impl Default for Bounds {
    fn default() -> Bounds {
        Bounds {
            enabled: false,
            left: 3.0,
            top: 5.0,
            right: 97.0,
            bottom: 95.0,
        }
    }
}

/// Círculo revelado na névoa.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Area {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Light {
    pub id: Id,
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub bright: f64,
    pub dim: f64,
    pub intensity: f64,
    pub color: String,
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Scene {
    pub name: String,
    pub image: Option<ImageRef>,
    pub grid: bool,
    pub grid_size: u16,
    pub fit: Fit,
    pub fog: bool,
    pub vision: Vision,
    pub vision_radius: f64,
    pub ambient_light: f64,
    pub bounds: Bounds,
    pub revealed: Vec<Area>,
    pub lights: Vec<Light>,
    /// Quem está fora da cena.
    pub excluded: BTreeSet<PlayerId>,
}

impl Default for Scene {
    fn default() -> Scene {
        Scene {
            name: "Nova cena".into(),
            image: None,
            grid: false,
            grid_size: 48,
            fit: Fit::default(),
            fog: false,
            vision: Vision::default(),
            vision_radius: 14.0,
            ambient_light: 0.0,
            bounds: Bounds::default(),
            revealed: Vec::new(),
            lights: Vec::new(),
            excluded: BTreeSet::new(),
        }
    }
}

/// A cena como alguém a recebe.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SceneView {
    #[default]
    Away,
    Here(Box<Scene>),
}

pub(crate) fn position(value: f64) -> f64 {
    value.clamp(0.0, 100.0)
}

pub(crate) fn sight(value: f64) -> f64 {
    value.clamp(3.0, 45.0)
}

/// Tira círculos quase cobertos por um anterior e guarda os mais novos.
fn dedupe(areas: &[Area]) -> Vec<Area> {
    let mut kept: Vec<Area> = Vec::new();
    for area in areas {
        let area = Area {
            x: position(area.x),
            y: position(area.y),
            radius: position(area.radius),
        };
        let covered = kept.iter().any(|other| {
            other.radius >= area.radius
                && (other.x - area.x).hypot(other.y - area.y) < area.radius * 0.45
        });
        if !covered {
            kept.push(area);
        }
    }
    kept.split_off(kept.len().saturating_sub(MAX_AREAS))
}

impl Light {
    fn normalized(&self) -> Light {
        let name = clean_line(&self.name, 80);
        let dim = sight(self.dim);
        Light {
            id: self.id,
            name: if name.is_empty() { "Luz".into() } else { name },
            x: position(self.x),
            y: position(self.y),
            bright: self.bright.clamp(1.0, dim),
            dim,
            intensity: self.intensity.clamp(0.0, 1.0),
            color: hex_color(&self.color, "#ffd27a"),
            enabled: self.enabled,
        }
    }
}

impl Scene {
    pub fn normalized(&self, members: &BTreeMap<PlayerId, Member>) -> Scene {
        let name = clean_line(&self.name, 80);
        let left = position(self.bounds.left);
        let top = position(self.bounds.top);
        Scene {
            name: if name.is_empty() {
                Scene::default().name
            } else {
                name
            },
            image: ImageRef::checked(&self.image),
            grid: self.grid,
            grid_size: self.grid_size.clamp(8, 256),
            fit: self.fit,
            fog: self.fog,
            vision: self.vision,
            vision_radius: sight(self.vision_radius),
            ambient_light: self.ambient_light.clamp(0.0, 1.0),
            bounds: Bounds {
                enabled: self.bounds.enabled,
                left,
                top,
                right: position(self.bounds.right).max(left),
                bottom: position(self.bounds.bottom).max(top),
            },
            revealed: dedupe(&self.revealed),
            lights: self
                .lights
                .iter()
                .take(MAX_LIGHTS)
                .map(Light::normalized)
                .collect(),
            excluded: self
                .excluded
                .iter()
                .filter(|p| members.contains_key(p))
                .copied()
                .collect(),
        }
    }
}
