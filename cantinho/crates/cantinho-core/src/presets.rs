//! Modelos de ficha prontos, exportados de `lib/sheet-systems.ts`.

use std::sync::OnceLock;

use serde::Deserialize;

use crate::sheet::Template;

#[derive(Debug, Deserialize)]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub description: String,
    pub template: Template,
}

pub fn presets() -> &'static [Preset] {
    static PRESETS: OnceLock<Vec<Preset>> = OnceLock::new();
    PRESETS.get_or_init(|| {
        // arquivo embutido na compilação e conferido pelos testes
        serde_json::from_str(include_str!("../assets/sheet-presets.json"))
            .expect("modelos embutidos válidos")
    })
}

pub fn template_from_preset(id: &str, next_version: u32) -> Option<Template> {
    let preset = presets().iter().find(|preset| preset.id == id)?;
    Some(Template {
        version: next_version,
        ..preset.template.clone()
    })
}

pub fn default_template() -> Template {
    // o primeiro modelo é o universal
    Template {
        version: 1,
        ..presets()[0].template.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::normalize_template;

    #[test]
    fn six_presets_in_order() {
        let ids: Vec<_> = presets().iter().map(|p| p.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "rpgcord-universal",
                "dnd-5e",
                "3det",
                "ordem-paranormal",
                "tormenta-20",
                "kult-divinity-lost"
            ]
        );
    }

    #[test]
    fn presets_survive_normalization() {
        for p in presets() {
            let n = normalize_template(&serde_json::to_value(&p.template).unwrap()).unwrap();
            assert_eq!(n.fields.len(), p.template.fields.len(), "{}", p.id);
            assert_eq!(
                (n.system_id.as_str(), n.system_name.as_str()),
                (p.id.as_str(), p.name.as_str())
            );
        }
    }

    #[test]
    fn field_counts_match_source() {
        let counts: Vec<_> = presets().iter().map(|p| p.template.fields.len()).collect();
        assert_eq!(counts, [14, 30, 20, 24, 24, 24]);
    }

    #[test]
    fn universal_is_renamed() {
        assert_eq!(presets()[0].name, "Cantinho Universal");
        assert_eq!(default_template().system_name, "Cantinho Universal");
        assert_eq!(default_template().version, 1);
    }

    #[test]
    fn from_preset_sets_version() {
        assert_eq!(template_from_preset("dnd-5e", 4).unwrap().version, 4);
        assert!(template_from_preset("x", 1).is_none());
    }
}
