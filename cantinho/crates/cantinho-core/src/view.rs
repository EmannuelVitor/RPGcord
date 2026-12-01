//! O que cada pessoa vê, e as diferenças entre duas visões dela.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    id::{Id, PlayerId},
    sheet::Template,
    state::{Character, Member, Roll, State},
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
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Delta {
    pub base: u64,
    pub revision: u64,
    pub meta: Option<(String, String)>,
    pub members: Option<BTreeMap<PlayerId, Member>>,
    pub template: Option<Template>,
    pub characters_set: Vec<Character>,
    pub characters_removed: Vec<Id>,
    pub rolls_added: Vec<Roll>,
    pub rolls_removed: Vec<Id>,
}

/// Quem não é membro não vê nada.
pub fn view_for(state: &State, who: PlayerId) -> Option<View> {
    if !state.members.contains_key(&who) {
        return None;
    }
    let shown: BTreeSet<&str> = state
        .template
        .fields
        .iter()
        .map(|f| f.id.as_str())
        .collect();
    let characters = state
        .characters
        .iter()
        .map(|(id, character)| {
            let mut character = character.clone();
            character
                .fields
                .retain(|key, _| shown.contains(key.as_str()));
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
    })
}

/// Só o que mudou de `old` para `new`, duas visões da mesma pessoa.
pub fn diff(old: &View, new: &View) -> Delta {
    let meta = (old.name != new.name || old.description != new.description)
        .then(|| (new.name.clone(), new.description.clone()));
    let old_rolls: BTreeSet<Id> = old.rolls.iter().map(|r| r.id).collect();
    let new_rolls: BTreeSet<Id> = new.rolls.iter().map(|r| r.id).collect();
    Delta {
        base: old.revision,
        revision: new.revision,
        meta,
        members: (old.members != new.members).then(|| new.members.clone()),
        template: (old.template != new.template).then(|| new.template.clone()),
        characters_set: new
            .characters
            .iter()
            .filter(|(id, character)| old.characters.get(id) != Some(character))
            .map(|(_, character)| character.clone())
            .collect(),
        characters_removed: old
            .characters
            .keys()
            .filter(|id| !new.characters.contains_key(id))
            .copied()
            .collect(),
        rolls_added: new
            .rolls
            .iter()
            .filter(|r| !old_rolls.contains(&r.id))
            .cloned()
            .collect(),
        rolls_removed: old_rolls.difference(&new_rolls).copied().collect(),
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
    for id in &delta.characters_removed {
        next.characters.remove(id);
    }
    for character in &delta.characters_set {
        next.characters.insert(character.id, character.clone());
    }
    next.rolls.retain(|r| !delta.rolls_removed.contains(&r.id));
    next.rolls.extend(delta.rolls_added.iter().cloned());
    Some(next)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::command::tests::*;
    use crate::command::Command;

    fn views(s: &State, who_n: u8) -> View {
        view_for(s, who(who_n)).unwrap()
    }

    #[test]
    fn stranger_gets_no_view() {
        assert!(view_for(&table(), who(STRANGER)).is_none());
        assert_eq!(views(&table(), A).you, who(A));
    }

    #[test]
    fn view_hides_fields_outside_template() {
        let mut s = run(&table(), A, update(10, &[("legacy-level", json!(2))])).unwrap();
        let template = json!({"fields":[{"id":"x","category":"skills","label":"X","type":"text"}]});
        s = run(&s, GM, Command::SetTemplate { template }).unwrap();
        assert!(views(&s, B).characters[&id(10)].fields.is_empty());
        assert!(!s.characters[&id(10)].fields.is_empty());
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
        assert_eq!((d.characters_set.len(), d.rolls_added.len()), (1, 0));
        assert!(d.characters_removed.is_empty() && d.rolls_removed.is_empty());
    }

    #[test]
    fn patch_refuses_wrong_base() {
        let s = table();
        let next = run(&s, B, d6()).unwrap();
        let (old, new) = (views(&s, B), views(&next, B));
        assert_eq!(patch(&new, &diff(&old, &new)), None);
    }
}
