//! O aparelho do mestre: o estado oficial e o que cada um recebe dele.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use serde::{Deserialize, Serialize};

use crate::{
    bestiary::{Secrets, MAX_CREATURES, MAX_NPCS},
    command::{apply, Command},
    env::Env,
    error::ErrorCode,
    id::{Id, PlayerId},
    map::ImageRef,
    note::{Note, MAX_NOTE_SEQ},
    pieces::{Token, TokenKind, MAX_ASSETS, MAX_TOKENS},
    protocol::{
        decode, encode, load, save, Body, Envelope, Event, Outbound, Transition, MAX_MESSAGE_BYTES,
    },
    sheet::{normalize_template, Template},
    state::{
        campaign_texts, required_name, Music, State, MAX_CHARACTERS, MAX_CHAT, MAX_CHAT_CHARS,
        MAX_MEMBERS, MAX_ROLLS,
    },
    text::{clean_line, clean_text},
    view::{diff, view_for},
};

pub const REMEMBERED_COMMANDS: usize = 500;
const KIND: &str = "authority";
const BACKUP: &str = "backup";

/// Folga de sobra para uma revisão nunca estourar.
const MAX_REVISION: u64 = u64::MAX / 4;

/// Passa o que veio de um arquivo pelas mesmas limpezas dos comandos.
fn cleaned(mut state: State) -> Result<State, ErrorCode> {
    (state.name, state.description) = campaign_texts(&state.name, &state.description)?;
    let raw = serde_json::to_value(&state.template).map_err(|_| ErrorCode::Invalid)?;
    state.template = Template {
        version: state.template.version,
        ..normalize_template(&raw)?
    };
    state.journal = clean_text(&state.journal, 20_000);
    if !Music::valid_video(&state.music.video) {
        state.music = Music::default();
    }
    state.initiative = state.initiative.normalized();
    state.scene = state.scene.normalized(&state.members);
    state.assets = state
        .assets
        .values()
        .map(|a| (a.id, a.normalized()))
        .collect();
    let mut tokens = BTreeMap::new();
    for token in state.tokens.values() {
        let mut token = token.normalized()?;
        token.locked_by = token.locked_by.filter(|p| state.members.contains_key(p));
        let spare = match token.kind {
            // sem personagem, ou um segundo pino do mesmo
            TokenKind::Hero { character } => {
                !state.characters.contains_key(&character)
                    || tokens.values().any(|t: &Token| t.kind == token.kind)
            }
            TokenKind::Monster { .. } => false,
        };
        if !spare {
            tokens.insert(token.id, token);
        }
    }
    state.tokens = tokens;
    state.creatures = state
        .creatures
        .values()
        .map(|c| (c.id, c.normalized()))
        .collect();
    state.npcs = state
        .npcs
        .values()
        .map(|n| (n.id, n.normalized(n.created_at, n.updated_at)))
        .collect();
    state.assign_chat_colors();
    for member in state.members.values_mut() {
        member.name = required_name(&member.name, 80)?;
        member.character = member
            .character
            .filter(|id| state.characters.contains_key(id));
    }
    for (id, character) in &mut state.characters {
        character.id = *id;
        character.name = clean_line(&character.name, 100);
        character.image = ImageRef::checked(&character.image);
        character
            .controllers
            .retain(|p| state.members.contains_key(p));
    }
    for roll in &mut state.rolls {
        roll.player_name = clean_line(&roll.player_name, 80);
        roll.outcome.results.truncate(20);
    }
    for message in &mut state.chat {
        message.from_name = clean_line(&message.from_name, 80);
        message.text = clean_text(&message.text, MAX_CHAT_CHARS);
        message.image = ImageRef::checked(&message.image);
    }
    let (gm, members) = (state.gm, &state.members);
    state.notes.retain(|author, note| {
        *note = note.cleaned();
        note.with.retain(|p| members.contains_key(p));
        *author == gm && note.is_shared()
    });
    // o que não couber numa mensagem deixaria os jogadores sem sincronizar para sempre
    let fits = state.members.keys().all(|&player| {
        view_for(&state, player).is_some_and(|view| {
            encode(&Envelope::new(state.id, Body::View { view })).len() <= MAX_MESSAGE_BYTES
        })
    });
    if !fits {
        return Err(ErrorCode::Invalid);
    }
    Ok(state)
}

fn rekey_set(players: &mut BTreeSet<PlayerId>, old: PlayerId, new: PlayerId) {
    if players.remove(&old) {
        players.insert(new);
    }
}

/// Tudo o que era de `old` no estado passa a ser de `new`.
fn rekey_player(state: &mut State, old: PlayerId, new: PlayerId) {
    let swap = |p: PlayerId| if p == old { new } else { p };
    let set = |s: &mut BTreeSet<PlayerId>| rekey_set(s, old, new);
    if let Some(member) = state.members.remove(&old) {
        state.members.insert(new, member);
    }
    for character in state.characters.values_mut() {
        character.owner = swap(character.owner);
        set(&mut character.controllers);
    }
    for token in state.tokens.values_mut() {
        token.locked_by = token.locked_by.map(swap);
    }
    for roll in &mut state.rolls {
        roll.player = swap(roll.player);
    }
    for message in &mut state.chat {
        message.from = swap(message.from);
        message.to = message.to.map(swap);
    }
    set(&mut state.scene.excluded);
    state.notes = std::mem::take(&mut state.notes)
        .into_iter()
        .map(|(author, mut note)| {
            set(&mut note.with);
            (swap(author), note)
        })
        .collect();
    state.note_seq = std::mem::take(&mut state.note_seq)
        .into_iter()
        .map(|(author, seq)| (swap(author), seq))
        .collect();
}

type Memory = VecDeque<(Id, Option<ErrorCode>)>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Authority {
    state: State,
    /// Resultado dos últimos comandos de cada pessoa, para repetições não valerem duas vezes.
    done: BTreeMap<PlayerId, Memory>,
    /// A nota do mestre, compartilhada ou não.
    #[serde(default)]
    note: Note,
}

/// Cópia de segurança lida de um arquivo, já conferida.
#[derive(Serialize, Deserialize)]
pub struct Backup {
    state: State,
    note: Note,
}

impl Backup {
    /// Só o próprio mestre restaura, e só um estado dentro dos limites.
    pub fn read(bytes: &[u8], me: PlayerId) -> Result<Backup, ErrorCode> {
        let backup: Backup = load(BACKUP, bytes)?;
        if backup.state.gm != me {
            return Err(ErrorCode::Forbidden);
        }
        backup.checked()
    }

    /// Uma cópia da conta de quem usa, feita por outro aparelho dela: o mestre passa a ser `me`.
    /// Para arquivos escolhidos pela pessoa, use [`Backup::read`].
    pub fn read_as(bytes: &[u8], me: PlayerId) -> Result<Backup, ErrorCode> {
        let mut backup: Backup = load(BACKUP, bytes)?;
        let old = backup.state.gm;
        if old != me {
            if backup.state.members.contains_key(&me) {
                return Err(ErrorCode::Invalid);
            }
            backup.rekey(old, me);
        }
        backup.checked()
    }

    /// A mesma cópia, como outra campanha.
    pub fn as_copy(mut self, id: Id, name: &str) -> Backup {
        self.state.id = id;
        self.state.name = clean_line(name, 80);
        self
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        save(BACKUP, self)
    }

    fn rekey(&mut self, old: PlayerId, new: PlayerId) {
        self.state.gm = new;
        rekey_player(&mut self.state, old, new);
        rekey_set(&mut self.note.with, old, new);
    }

    fn checked(self) -> Result<Backup, ErrorCode> {
        let backup = self;
        let state = &backup.state;
        let me = state.gm;
        let fits = state.members.contains_key(&me)
            // uma revisão absurda estouraria na próxima mudança
            && state.revision <= MAX_REVISION
            && state.note_seq.values().all(|&seq| seq <= MAX_NOTE_SEQ)
            && state.members.len() <= MAX_MEMBERS
            && state.characters.len() <= MAX_CHARACTERS
            && state.rolls.len() <= MAX_ROLLS
            && state.chat.len() <= MAX_CHAT
            && state.creatures.len() <= MAX_CREATURES
            && state.npcs.len() <= MAX_NPCS
            && state.tokens.len() <= MAX_TOKENS
            && state.assets.len() <= MAX_ASSETS;
        if !fits {
            return Err(ErrorCode::Invalid);
        }
        let Backup { state, note } = backup;
        Ok(Backup {
            state: cleaned(state)?,
            note: note.cleaned(),
        })
    }

    pub fn campaign(&self) -> Id {
        self.state.id
    }

    pub fn name(&self) -> &str {
        &self.state.name
    }
}

impl Authority {
    pub fn new(state: State) -> Authority {
        Authority {
            state,
            done: BTreeMap::new(),
            note: Note::default(),
        }
    }

    pub fn note(&self) -> &Note {
        &self.note
    }

    /// Todas as imagens que a campanha usa, visíveis ou não.
    pub fn images(&self) -> BTreeSet<String> {
        let state = &self.state;
        let tokens = state.tokens.values().filter_map(|token| match &token.kind {
            TokenKind::Monster { image, .. } => image.as_ref(),
            TokenKind::Hero { .. } => None,
        });
        let assets = state.assets.values().filter_map(|a| a.image.as_ref());
        let creatures = state.creatures.values().filter_map(|c| c.image.as_ref());
        let chat = state.chat.iter().filter_map(|m| m.image.as_ref());
        let portraits = state.characters.values().filter_map(|c| c.image.as_ref());
        state
            .scene
            .image
            .iter()
            .chain(tokens)
            .chain(assets)
            .chain(creatures)
            .chain(chat)
            .chain(portraits)
            .map(|image| image.hash.clone())
            .collect()
    }

    pub fn secrets(&self) -> Secrets {
        Secrets {
            creatures: self.state.creatures.clone(),
            npcs: self.state.npcs.clone(),
        }
    }

    /// Grava a nota do mestre e a leva a quem ela foi compartilhada.
    pub fn save_note(
        &self,
        id: Id,
        note: Note,
        env: &mut Env,
    ) -> Result<Transition<Authority>, ErrorCode> {
        let gm = self.state.gm;
        let note = Note {
            with_gm: false,
            ..note.cleaned()
        };
        let mut transition = if note.is_shared() || self.state.notes.contains_key(&gm) {
            let last = self.state.note_seq.get(&gm).copied().unwrap_or(0);
            let publication = note.publication(env.now_ms.max(last.saturating_add(1)));
            let state = apply(&self.state, gm, &publication, env)?;
            self.advance(state, gm, id)
        } else {
            let mut transition = Transition::quiet(self.clone());
            transition.events.push(Event::Changed {
                campaign: self.state.id,
            });
            transition
        };
        transition.next.note = note;
        Ok(transition)
    }

    /// Arquivo com a campanha e os segredos do mestre, sem as notas dos jogadores. Não é cifrado.
    pub fn backup(&self) -> Vec<u8> {
        let mut state = self.state.clone();
        state.notes.retain(|author, _| *author == state.gm);
        // sussurros entre jogadores não vão para o arquivo nem para a nuvem
        let gm = state.gm;
        state.chat.retain(|message| message.read_by(gm));
        save(
            BACKUP,
            &Backup {
                state,
                note: self.note.clone(),
            },
        )
    }

    /// Como [`Authority::restore`], para a cópia que vem de outro aparelho da mesma conta: a nota
    /// do mestre é a da cópia, e só as dos jogadores ficam as de agora.
    pub fn adopt(
        backup: Backup,
        current: Option<&Authority>,
        env: &mut Env,
    ) -> Transition<Authority> {
        let gm = backup.state.gm;
        let (note, shared) = (backup.note.clone(), backup.state.notes.get(&gm).cloned());
        let mut transition = Authority::restore(backup, current, env);
        transition.next.note = note;
        match shared {
            Some(shared) => drop(transition.next.state.notes.insert(gm, shared)),
            None => drop(transition.next.state.notes.remove(&gm)),
        }
        transition
    }

    /// Restaura sobre `current`, se houver. As notas valem as de agora: o que alguém recolheu
    /// depois da cópia não volta.
    pub fn restore(
        backup: Backup,
        current: Option<&Authority>,
        env: &mut Env,
    ) -> Transition<Authority> {
        let Backup {
            mut state,
            mut note,
        } = backup;
        if let Some(current) = current {
            note = current.note.clone();
            state.notes = current.state.notes.clone();
            for (&author, &seq) in &current.state.note_seq {
                let known = state.note_seq.entry(author).or_default();
                *known = seq.max(*known);
            }
        }
        let members = &state.members;
        state.notes.retain(|author, shared| {
            shared.with.retain(|p| members.contains_key(p));
            members.contains_key(author) && shared.is_shared()
        });
        // acima de tudo o que os jogadores possam ter visto
        let seen = current.map_or(0, |c| c.state.revision);
        state.revision = state.revision.max(seen).max(env.now_ms).saturating_add(1);
        let next = Authority {
            state,
            done: current.map(|c| c.done.clone()).unwrap_or_default(),
            note,
        };
        let gm = next.state.gm;
        let mut everyone: BTreeSet<PlayerId> = next.state.members.keys().copied().collect();
        if let Some(current) = current {
            everyone.extend(current.state.members.keys());
        }
        let outbound = everyone
            .into_iter()
            .filter(|&player| player != gm)
            .map(|player| next.message(player, next.full(player)))
            .collect();
        let events = vec![Event::Changed {
            campaign: next.state.id,
        }];
        Transition {
            next,
            outbound,
            events,
        }
    }

    /// A visão inteira de alguém, ou o aviso de que não participa.
    fn full(&self, player: PlayerId) -> Body {
        match view_for(&self.state, player) {
            Some(view) => Body::View { view },
            None => Body::Removed {
                revision: self.state.revision,
            },
        }
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        save(KIND, self)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Authority, ErrorCode> {
        let mut authority: Authority = load(KIND, bytes)?;
        authority.state.assign_chat_colors();
        Ok(authority)
    }

    /// Comando do próprio mestre.
    pub fn local(
        &self,
        id: Id,
        command: &Command,
        env: &mut Env,
    ) -> Result<Transition<Authority>, ErrorCode> {
        let gm = self.state.gm;
        let mut transition = match self.remembered(gm, id) {
            Some(Some(error)) => return Err(error),
            Some(None) => Transition::quiet(self.clone()),
            None => {
                let state = apply(&self.state, gm, command, env)?;
                self.advance(state, gm, id)
            }
        };
        transition.events.push(Event::CommandDone {
            campaign: self.state.id,
            id,
            error: None,
        });
        Ok(transition)
    }

    /// Mensagem de outro aparelho, já com a identidade conferida pelo transporte.
    pub fn receive(
        &self,
        from: PlayerId,
        bytes: &[u8],
        env: &mut Env,
    ) -> Result<Transition<Authority>, ErrorCode> {
        let envelope = decode(bytes)?;
        if envelope.campaign != self.state.id {
            return Err(ErrorCode::Protocol);
        }
        match envelope.body {
            Body::Hello { revision } => Ok(self.hello(from, revision)),
            Body::Command { id, command } => Ok(self.remote(from, id, &command, env)),
            Body::View { .. }
            | Body::Delta { .. }
            | Body::Ack { .. }
            | Body::Removed { .. }
            | Body::WantImage { .. }
            | Body::Image { .. } => Err(ErrorCode::Protocol),
        }
    }

    fn hello(&self, from: PlayerId, seen: u64) -> Transition<Authority> {
        let mut next = self.clone();
        let ahead = seen > self.state.revision && seen <= MAX_REVISION;
        let member = self.state.members.contains_key(&from);
        // quem viu mais que eu (restauração com relógio atrasado) ignoraria tudo o que mando
        if ahead && member {
            next.state.revision = seen + 1;
        }
        let mut body = next.full(from);
        if let Body::Removed { revision } = &mut body {
            if ahead {
                *revision = seen;
            }
        }
        let message = next.message(from, body);
        let mut transition = Transition::quiet(next);
        transition.outbound.push(message);
        transition
    }

    fn remote(
        &self,
        from: PlayerId,
        id: Id,
        command: &Command,
        env: &mut Env,
    ) -> Transition<Authority> {
        let ack = |error| self.message(from, Body::Ack { id, error });
        if let Some(error) = self.remembered(from, id) {
            let mut transition = Transition::quiet(self.clone());
            transition.outbound.push(ack(error));
            return transition;
        }
        // estranhos não ocupam memória
        if !self.state.members.contains_key(&from) {
            let mut transition = Transition::quiet(self.clone());
            transition.outbound.push(ack(Some(ErrorCode::NotMember)));
            return transition;
        }
        match apply(&self.state, from, command, env) {
            Ok(state) => {
                let mut transition = self.advance(state, from, id);
                transition.outbound.push(ack(None));
                transition
            }
            Err(error) => {
                let mut next = self.clone();
                next.remember(from, id, Some(error));
                let mut transition = Transition::quiet(next);
                transition.outbound.push(ack(Some(error)));
                transition
            }
        }
    }

    /// O participante `from` passa a jogar pelo aparelho `to`, com tudo o que era dele. O aparelho
    /// antigo não recebe nada: para ele a mesa não acabou, só está aberta em outro lugar.
    pub fn move_member(
        &self,
        from: PlayerId,
        to: PlayerId,
    ) -> Result<Transition<Authority>, ErrorCode> {
        let members = &self.state.members;
        if !members.contains_key(&from) {
            return Err(ErrorCode::NotFound);
        }
        if from == self.state.gm || members.contains_key(&to) {
            return Err(ErrorCode::Invalid);
        }
        let mut next = self.clone();
        rekey_player(&mut next.state, from, to);
        rekey_set(&mut next.note.with, from, to);
        next.done.remove(&from);
        next.state.revision += 1;
        let gm = next.state.gm;
        let others = next.state.members.keys().filter(|&&p| p != gm);
        let outbound = others.map(|&p| next.message(p, next.full(p))).collect();
        let events = vec![Event::Changed {
            campaign: next.state.id,
        }];
        Ok(Transition {
            next,
            outbound,
            events,
        })
    }

    /// Adota o estado novo e avisa cada jogador do que mudou para ele.
    fn advance(&self, state: State, author: PlayerId, id: Id) -> Transition<Authority> {
        let mut next = Authority {
            state,
            done: self.done.clone(),
            note: self.note.clone(),
        };
        next.remember(author, id, None);
        let mut everyone: Vec<PlayerId> = self.state.members.keys().copied().collect();
        everyone.extend(
            next.state
                .members
                .keys()
                .filter(|p| !self.state.members.contains_key(p)),
        );
        let outbound = everyone
            .into_iter()
            .filter(|&player| player != self.state.gm)
            .filter_map(|player| {
                let before = view_for(&self.state, player);
                let body = match (before, view_for(&next.state, player)) {
                    (Some(old), Some(new)) => Body::Delta {
                        delta: diff(&old, &new),
                    },
                    (None, Some(view)) => Body::View { view },
                    (Some(_), None) => Body::Removed {
                        revision: next.state.revision,
                    },
                    (None, None) => return None,
                };
                Some(next.message(player, body))
            })
            .collect();
        let events = vec![Event::Changed {
            campaign: next.state.id,
        }];
        Transition {
            next,
            outbound,
            events,
        }
    }

    fn message(&self, to: PlayerId, body: Body) -> Outbound {
        Outbound {
            to,
            bytes: encode(&Envelope::new(self.state.id, body)),
        }
    }

    fn remembered(&self, author: PlayerId, id: Id) -> Option<Option<ErrorCode>> {
        let memory = self.done.get(&author)?;
        memory
            .iter()
            .find(|(done, _)| *done == id)
            .map(|(_, error)| *error)
    }

    fn remember(&mut self, author: PlayerId, id: Id, error: Option<ErrorCode>) {
        let memory = self.done.entry(author).or_default();
        memory.push_back((id, error));
        while memory.len() > REMEMBERED_COMMANDS {
            memory.pop_front();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::tests::*;
    use crate::env::FixedEntropy;
    use crate::protocol::{decode, encode};

    fn send(a: &Authority, from: u8, body: Body) -> Result<Transition<Authority>, ErrorCode> {
        let bytes = encode(&Envelope::new(a.state().id, body));
        let mut entropy = FixedEntropy(from);
        let mut env = Env {
            now_ms: 5,
            entropy: &mut entropy,
        };
        a.receive(who(from), &bytes, &mut env)
    }

    fn command(a: &Authority, from: u8, n: u8, command: Command) -> Transition<Authority> {
        send(a, from, Body::Command { id: id(n), command }).unwrap()
    }

    fn sent(t: &Transition<Authority>, to: u8) -> Vec<Body> {
        t.outbound
            .iter()
            .filter(|o| o.to == who(to))
            .map(|o| decode(&o.bytes).unwrap().body)
            .collect()
    }

    fn new() -> Authority {
        Authority::new(table())
    }

    fn ack(n: u8, error: Option<ErrorCode>) -> Body {
        Body::Ack { id: id(n), error }
    }

    #[test]
    fn accepted_command_acks_and_sends_delta() {
        let t = command(&new(), A, 50, d6());
        let to_a = sent(&t, A);
        assert!(matches!(to_a[0], Body::Delta { .. }));
        assert_eq!(to_a[1], ack(50, None));
        assert!(matches!(sent(&t, B)[..], [Body::Delta { .. }]));
        assert!(sent(&t, GM).is_empty());
        assert!(t.events.contains(&Event::Changed { campaign: id(100) }));
    }

    #[test]
    fn duplicate_command_applies_once() {
        let first = command(&new(), A, 50, d6());
        let again = command(&first.next, A, 50, d6());
        assert_eq!(
            again.next.state().rolls.len(),
            first.next.state().rolls.len()
        );
        assert_eq!(sent(&again, A), [ack(50, None)]);
        assert!(sent(&again, B).is_empty());
    }

    #[test]
    fn same_id_from_two_members_both_apply() {
        let first = command(&new(), A, 50, d6());
        let second = command(&first.next, B, 50, d6());
        assert_eq!(second.next.state().rolls.len(), 3);
    }

    #[test]
    fn rejected_command_is_remembered() {
        let first = command(&new(), B, 50, update(10, &[]));
        assert_eq!(sent(&first, B), [ack(50, Some(ErrorCode::Forbidden))]);
        assert!(sent(&first, A).is_empty());
        // o mesmo ID continua recusado, mesmo com um comando que agora passaria
        let again = command(&first.next, B, 50, d6());
        assert_eq!(sent(&again, B), [ack(50, Some(ErrorCode::Forbidden))]);
        assert_eq!(again.next.state(), first.next.state());
    }

    #[test]
    fn removed_member_gets_removed_and_further_commands_refused() {
        let mut entropy = FixedEntropy(0);
        let mut env = Env {
            now_ms: 5,
            entropy: &mut entropy,
        };
        let t = new()
            .local(id(60), &Command::RemoveMember { player: who(B) }, &mut env)
            .unwrap();
        let revision = t.next.state().revision;
        assert_eq!(sent(&t, B), [Body::Removed { revision }]);
        let after = command(&t.next, B, 61, d6());
        assert_eq!(sent(&after, B), [ack(61, Some(ErrorCode::NotMember))]);
    }

    #[test]
    fn added_member_gets_full_view() {
        let mut entropy = FixedEntropy(0);
        let mut env = Env {
            now_ms: 5,
            entropy: &mut entropy,
        };
        let add = Command::AddMember {
            player: who(4),
            name: "Caio".into(),
        };
        let t = new().local(id(60), &add, &mut env).unwrap();
        assert!(matches!(sent(&t, 4)[..], [Body::View { .. }]));
        let done = Event::CommandDone {
            campaign: id(100),
            id: id(60),
            error: None,
        };
        assert!(t.events.contains(&done));
        let again = t.next.local(id(60), &add, &mut env).unwrap();
        assert!(again.outbound.is_empty());
    }

    #[test]
    fn rejected_local_command_is_an_error() {
        let mut entropy = FixedEntropy(0);
        let mut env = Env {
            now_ms: 5,
            entropy: &mut entropy,
        };
        let got = new().local(id(60), &Command::Leave, &mut env);
        assert_eq!(got.err(), Some(ErrorCode::Forbidden));
    }

    #[test]
    fn member_hello_gets_view() {
        let t = send(&new(), A, Body::Hello { revision: 0 }).unwrap();
        assert!(matches!(sent(&t, A)[..], [Body::View { .. }]));
    }

    #[test]
    fn stranger_learns_nothing() {
        let t = send(&new(), STRANGER, Body::Hello { revision: 0 }).unwrap();
        assert_eq!(t.outbound.len(), 1);
        assert!(matches!(sent(&t, STRANGER)[..], [Body::Removed { .. }]));
        let c = command(&new(), STRANGER, 50, d6());
        assert_eq!(c.outbound.len(), 1);
        assert_eq!(sent(&c, STRANGER), [ack(50, Some(ErrorCode::NotMember))]);
        assert_eq!(c.next.to_bytes(), new().to_bytes());
    }

    #[test]
    fn wrong_campaign_or_direction_is_protocol_error() {
        let a = new();
        let other = encode(&Envelope::new(id(1), Body::Hello { revision: 0 }));
        let mut entropy = FixedEntropy(0);
        let mut env = Env {
            now_ms: 5,
            entropy: &mut entropy,
        };
        assert_eq!(
            a.receive(who(A), &other, &mut env).err(),
            Some(ErrorCode::Protocol)
        );
        assert_eq!(send(&a, A, ack(1, None)).err(), Some(ErrorCode::Protocol));
        assert_eq!(
            a.receive(who(A), b"{", &mut env).err(),
            Some(ErrorCode::Protocol)
        );
    }

    #[test]
    fn remembers_only_the_last_500_per_member() {
        let mut a = new();
        for n in 0..=500u32 {
            let command_id = Id::parse(&format!("{:032x}", n + 1000)).unwrap();
            let body = Body::Command {
                id: command_id,
                command: update(99, &[]),
            };
            a = send(&a, A, body).unwrap().next;
        }
        assert_eq!(a.done[&who(A)].len(), REMEMBERED_COMMANDS);
    }

    #[test]
    fn bytes_roundtrip_keeps_dedup_memory() {
        let first = command(&new(), A, 50, d6());
        let restored = Authority::from_bytes(&first.next.to_bytes()).unwrap();
        assert_eq!(restored.state(), first.next.state());
        let again = command(&restored, A, 50, d6());
        assert_eq!(
            again.next.state().rolls.len(),
            first.next.state().rolls.len()
        );
    }

    #[test]
    fn from_bytes_rejects_unknown_format() {
        for bytes in [&b"x"[..], br#"{"format":9,"kind":"authority","data":{}}"#] {
            assert_eq!(
                Authority::from_bytes(bytes).err(),
                Some(ErrorCode::Protocol)
            );
        }
    }
}

#[cfg(test)]
#[path = "backup_owner_tests.rs"]
mod owner_tests;
