//! Modelo de ficha e validação dos valores.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    error::ErrorCode,
    text::{clean_line, clean_text},
};

pub const MAX_SHEET_BYTES: usize = 65_536;
const MAX_FIELDS: usize = 120;
const MAX_NUMBER: f64 = 1e9;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Attributes,
    Skills,
    Abilities,
    Inventory,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldType {
    Text,
    Number,
    Status,
    Checkbox,
    Counter,
    Richtext,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FieldValue {
    Bool(bool),
    Number(f64),
    Text(String),
    Status { current: f64, max: f64 },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Field {
    pub id: String,
    pub category: Category,
    #[serde(rename = "type")]
    pub field_type: FieldType,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub formula: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_value: Option<FieldValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_max: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Template {
    pub name: String,
    pub version: u32,
    pub system_id: String,
    pub system_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_pdf_url: Option<String>,
    pub fields: Vec<Field>,
}

/// Texto limpo do campo `key`; ausente ou vazio vira `None`.
fn line(raw: &Value, key: &str, max: usize) -> Option<String> {
    let text = clean_line(raw.get(key)?.as_str()?, max);
    (!text.is_empty()).then_some(text)
}

fn number(raw: &Value, key: &str) -> Option<f64> {
    raw.get(key)?.as_f64()
}

fn parse_field(raw: &Value, index: usize, used: &mut BTreeSet<String>) -> Option<Field> {
    let category: Category = serde_json::from_value(raw.get("category")?.clone()).ok()?;
    let field_type: FieldType = serde_json::from_value(raw.get("type")?.clone()).ok()?;
    let label = line(raw, "label", 100)?;
    let requested = line(raw, "id", 100).unwrap_or_else(|| format!("field-{}", index + 1));
    let mut id = requested.clone();
    let mut suffix = 2;
    while used.contains(&id) {
        id = format!("{requested}-{suffix}");
        suffix += 1;
    }
    used.insert(id.clone());

    let default = raw.get("defaultValue");
    let default_number = default.and_then(Value::as_f64).unwrap_or(0.0);
    let default_value = match field_type {
        FieldType::Checkbox => FieldValue::Bool(default.and_then(Value::as_bool).unwrap_or(false)),
        FieldType::Number | FieldType::Counter | FieldType::Status => {
            FieldValue::Number(default_number)
        }
        FieldType::Text | FieldType::Richtext => FieldValue::Text(clean_text(
            default.and_then(Value::as_str).unwrap_or(""),
            2000,
        )),
    };
    Some(Field {
        id,
        category,
        field_type,
        label,
        placeholder: line(raw, "placeholder", 240),
        formula: line(raw, "formula", 500),
        default_value: Some(default_value),
        default_max: (field_type == FieldType::Status)
            .then(|| number(raw, "defaultMax").unwrap_or(default_number)),
        min: number(raw, "min"),
        max: number(raw, "max"),
    })
}

/// Aceita um modelo vindo de fora. Sem nenhum campo válido, é recusado.
pub fn normalize_template(raw: &Value) -> Result<Template, ErrorCode> {
    let candidates = raw
        .get("fields")
        .and_then(Value::as_array)
        .ok_or(ErrorCode::Invalid)?;
    let mut used = BTreeSet::new();
    let fields: Vec<Field> = candidates
        .iter()
        .take(MAX_FIELDS)
        .enumerate()
        .filter_map(|(index, candidate)| parse_field(candidate, index, &mut used))
        .collect();
    if fields.is_empty() {
        return Err(ErrorCode::Invalid);
    }
    let system_id = line(raw, "systemId", 100).unwrap_or_else(|| "custom".into());
    let system_name = line(raw, "systemName", 120).unwrap_or_else(|| {
        if system_id == "rpgcord-universal" {
            "Cantinho Universal".into()
        } else {
            "Modelo personalizado".into()
        }
    });
    Ok(Template {
        name: line(raw, "name", 120).unwrap_or_else(|| "Ficha da campanha".into()),
        // a conversão de f64 para u32 satura; o mínimo é 1
        version: (number(raw, "version").unwrap_or(1.0).round() as u32).max(1),
        system_id,
        system_name,
        source_pdf_url: line(raw, "sourcePdfUrl", 2000),
        fields,
    })
}

pub fn default_value(field: &Field) -> FieldValue {
    let stored = field.default_value.as_ref();
    let stored_number = match stored {
        Some(FieldValue::Number(n)) => *n,
        _ => 0.0,
    };
    match field.field_type {
        FieldType::Checkbox => FieldValue::Bool(matches!(stored, Some(FieldValue::Bool(true)))),
        FieldType::Number | FieldType::Counter => FieldValue::Number(stored_number),
        FieldType::Status => FieldValue::Status {
            current: stored_number,
            max: field.default_max.unwrap_or(stored_number),
        },
        FieldType::Text | FieldType::Richtext => FieldValue::Text(match stored {
            Some(FieldValue::Text(text)) => text.clone(),
            _ => String::new(),
        }),
    }
}

/// `max` e `min` em sequência: um modelo pode trazer limites invertidos, e `clamp` entraria em pânico.
fn bounded(field: &Field, value: f64) -> f64 {
    let value = field.min.map_or(value, |min| value.max(min));
    let value = field.max.map_or(value, |max| value.min(max));
    value.clamp(-MAX_NUMBER, MAX_NUMBER)
}

/// Valor vindo de fora para um campo; tipo errado é ignorado.
pub fn clean_value(field: &Field, raw: &Value) -> Option<FieldValue> {
    Some(match field.field_type {
        FieldType::Checkbox => FieldValue::Bool(raw.as_bool()?),
        FieldType::Number | FieldType::Counter => FieldValue::Number(bounded(field, raw.as_f64()?)),
        FieldType::Status => FieldValue::Status {
            current: bounded(field, number(raw, "current")?),
            max: bounded(field, number(raw, "max")?),
        },
        FieldType::Text => FieldValue::Text(clean_line(raw.as_str()?, 500)),
        FieldType::Richtext => FieldValue::Text(clean_text(raw.as_str()?, 20_000)),
    })
}

/// Valores guardados que o modelo atual mostra, ajustados ao tipo e aos limites de agora.
pub fn fitted_fields(
    template: &Template,
    stored: &BTreeMap<String, FieldValue>,
) -> BTreeMap<String, FieldValue> {
    template
        .fields
        .iter()
        .filter_map(|field| {
            let raw = serde_json::to_value(stored.get(&field.id)?).ok()?;
            Some((field.id.clone(), clean_value(field, &raw)?))
        })
        .collect()
}

/// Tamanho em JSON.
pub fn json_len<T: Serialize + ?Sized>(value: &T) -> usize {
    // estes tipos sempre serializam; se um dia não, contam como grandes demais
    serde_json::to_vec(value).map_or(usize::MAX, |bytes| bytes.len())
}

/// O que cabe de uma ficha numa visão: os campos na ordem do modelo, até `MAX_SHEET_BYTES`.
pub fn shown_fields(
    template: &Template,
    stored: &BTreeMap<String, FieldValue>,
) -> BTreeMap<String, FieldValue> {
    let mut fitted = fitted_fields(template, stored);
    // chaves do objeto, menos a vírgula que o primeiro campo não tem
    let mut used = 1;
    template
        .fields
        .iter()
        .filter_map(|field| {
            let value = fitted.remove(&field.id)?;
            let size = json_len(&field.id) + json_len(&value) + 2;
            if used + size > MAX_SHEET_BYTES {
                return None;
            }
            used += size;
            Some((field.id.clone(), value))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn field(kind: &str, min: Option<f64>, max: Option<f64>) -> Field {
        let mut raw = json!({"id":"f","category":"attributes","label":"F","type":kind});
        if let Some(v) = min {
            raw["min"] = json!(v);
        }
        if let Some(v) = max {
            raw["max"] = json!(v);
        }
        normalize_template(&json!({ "fields": [raw] }))
            .unwrap()
            .fields
            .remove(0)
    }

    fn ids(t: &Template) -> Vec<&str> {
        t.fields.iter().map(|f| f.id.as_str()).collect()
    }

    #[test]
    fn sanitizes_and_renames_duplicates() {
        let t = normalize_template(
            &json!({"name":"  Modelo importado  ","version":-2,"fields":[
            {"id":"power","category":"attributes","label":"Poder","type":"number","defaultValue":3},
            {"id":"power","category":"skills","label":"Poder treinado","type":"checkbox"},
            {"id":"ignored","category":"attributes","label":"","type":"text"}]}),
        )
        .unwrap();
        assert_eq!((t.name.as_str(), t.version), ("Modelo importado", 1));
        assert_eq!(ids(&t), ["power", "power-2"]);
        assert_eq!(t.system_id, "custom");
        assert_eq!(t.system_name, "Modelo personalizado");
    }

    #[test]
    fn rejects_without_valid_fields() {
        for v in [
            json!(null),
            json!({"fields":"x"}),
            json!({"fields":[]}),
            json!({"fields":[{"type":"?"}, 3]}),
        ] {
            assert_eq!(
                normalize_template(&v).unwrap_err(),
                ErrorCode::Invalid,
                "{v}"
            );
        }
    }

    #[test]
    fn keeps_at_most_120_fields() {
        let fields: Vec<_> = (0..200)
            .map(|i| json!({"id":format!("f{i}"),"category":"skills","label":"x","type":"text"}))
            .collect();
        assert_eq!(
            normalize_template(&json!({ "fields": fields }))
                .unwrap()
                .fields
                .len(),
            120
        );
    }

    #[test]
    fn number_is_clamped_to_field_and_global_bounds() {
        assert_eq!(
            clean_value(&field("number", Some(0.0), Some(10.0)), &json!(99)),
            Some(FieldValue::Number(10.0))
        );
        assert_eq!(
            clean_value(&field("number", None, None), &json!(1e300)),
            Some(FieldValue::Number(1e9))
        );
        assert_eq!(
            clean_value(&field("counter", None, None), &json!(-1e300)),
            Some(FieldValue::Number(-1e9))
        );
    }

    #[test]
    fn inverted_bounds_do_not_panic() {
        assert!(clean_value(&field("number", Some(10.0), Some(0.0)), &json!(5)).is_some());
    }

    #[test]
    fn status_parts_are_clamped_separately() {
        assert_eq!(
            clean_value(
                &field("status", Some(0.0), Some(999.0)),
                &json!({"current":-5,"max":5000})
            ),
            Some(FieldValue::Status {
                current: 0.0,
                max: 999.0
            })
        );
    }

    #[test]
    fn wrong_types_are_ignored() {
        assert_eq!(clean_value(&field("number", None, None), &json!("5")), None);
        assert_eq!(clean_value(&field("checkbox", None, None), &json!(1)), None);
        assert_eq!(
            clean_value(&field("status", None, None), &json!({"current":1})),
            None
        );
        assert_eq!(clean_value(&field("text", None, None), &json!({})), None);
    }

    #[test]
    fn text_limits() {
        let long = "a\n".repeat(30_000);
        let Some(FieldValue::Text(line)) = clean_value(&field("text", None, None), &json!(long))
        else {
            panic!()
        };
        assert_eq!((line.chars().count(), line.contains('\n')), (500, false));
        let Some(FieldValue::Text(rich)) =
            clean_value(&field("richtext", None, None), &json!(long))
        else {
            panic!()
        };
        assert_eq!((rich.chars().count(), rich.contains('\n')), (20_000, true));
    }

    #[test]
    fn defaults_by_type() {
        assert_eq!(
            default_value(&field("checkbox", None, None)),
            FieldValue::Bool(false)
        );
        assert_eq!(
            default_value(&field("number", None, None)),
            FieldValue::Number(0.0)
        );
        assert_eq!(
            default_value(&field("status", None, None)),
            FieldValue::Status {
                current: 0.0,
                max: 0.0
            }
        );
        assert_eq!(
            default_value(&field("text", None, None)),
            FieldValue::Text(String::new())
        );
    }

    #[test]
    fn universal_without_system_name_gets_new_name() {
        let t = normalize_template(&json!({"systemId":"rpgcord-universal","fields":[
            {"category":"skills","label":"x","type":"text"}]}))
        .unwrap();
        assert_eq!(t.system_name, "Cantinho Universal");
        assert_eq!(ids(&t), ["field-1"]);
    }

    #[test]
    fn template_roundtrips_through_json() {
        let t = normalize_template(&json!({"fields":[
            {"category":"attributes","label":"Vida","type":"status","defaultValue":3,"defaultMax":9,"min":0}]}))
        .unwrap();
        let again = normalize_template(&serde_json::to_value(&t).unwrap()).unwrap();
        assert_eq!(t, again);
        assert_eq!(
            default_value(&t.fields[0]),
            FieldValue::Status {
                current: 3.0,
                max: 9.0
            }
        );
    }
}
