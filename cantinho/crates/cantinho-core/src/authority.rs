//! O aparelho do mestre: o estado oficial e o que cada um recebe dele.

use std::collections::{BTreeMap, VecDeque};

use serde::{Deserialize, Serialize};

use crate::{
    command::{apply, Command},
    env::Env,
    error::ErrorCode,
    id::{Id, PlayerId},
    protocol::{decode, encode, load, save, Body, Envelope, Event, Outbound, Transition},
    state::State,
    view::{diff, view_for},
};

pub const REMEMBERED_COMMANDS: usize = 500;
const KIND: &str = "authority";

type Memory = VecDeque<(Id, Option<ErrorCode>)>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Authority {
    state: State,
    /// Resultado dos últimos comandos de cada pessoa, para repetições não valerem duas vezes.
    done: BTreeMap<PlayerId, Memory>,
}

impl Authority {
    pub fn new(state: State) -> Authority {
        Authority {
            state,
            done: BTreeMap::new(),
        }
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        save(KIND, self)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Authority, ErrorCode> {
        load(KIND, bytes)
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
            Body::Hello { .. } => {
                let body = match view_for(&self.state, from) {
                    Some(view) => Body::View { view },
                    None => Body::Removed {
                        revision: self.state.revision,
                    },
                };
                let mut transition = Transition::quiet(self.clone());
                transition.outbound.push(self.message(from, body));
                Ok(transition)
            }
            Body::Command { id, command } => Ok(self.remote(from, id, &command, env)),
            Body::View { .. } | Body::Delta { .. } | Body::Ack { .. } | Body::Removed { .. } => {
                Err(ErrorCode::Protocol)
            }
        }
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

    /// Adota o estado novo e avisa cada jogador do que mudou para ele.
    fn advance(&self, state: State, author: PlayerId, id: Id) -> Transition<Authority> {
        let mut next = Authority {
            state,
            done: self.done.clone(),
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
