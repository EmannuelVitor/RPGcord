//! O aparelho de um jogador: a visão recebida e os comandos ainda não confirmados.

use serde::{Deserialize, Serialize};

use crate::{
    command::Command,
    error::ErrorCode,
    id::{Id, PlayerId},
    note::{Note, MAX_NOTE_SEQ},
    protocol::{decode, encode, load, save, Body, Envelope, Event, Outbound, Transition},
    view::{patch, View},
};

#[cfg(test)]
use crate::state::State;

pub const MAX_PENDING: usize = 200;
const KIND: &str = "replica";

fn is_publication(command: &Command) -> bool {
    matches!(command, Command::PublishNote { .. })
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pending {
    pub id: Id,
    pub command: Command,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Replica {
    campaign: Id,
    me: PlayerId,
    gm: PlayerId,
    view: Option<View>,
    pending: Vec<Pending>,
    /// Revisão da última remoção: visões até ela estão vencidas.
    removed_at: u64,
    /// A minha nota, compartilhada ou não.
    #[serde(default)]
    note: Note,
    /// A última publicação enfileirada deixou a nota compartilhada.
    #[serde(default)]
    note_published: bool,
    #[serde(default)]
    note_seq: u64,
    /// Revisão em que já se tentou acertar a nota com o mestre.
    #[serde(default)]
    note_tried: u64,
}

impl Replica {
    pub fn new(campaign: Id, me: PlayerId, gm: PlayerId) -> Replica {
        Replica {
            campaign,
            me,
            gm,
            view: None,
            pending: Vec::new(),
            removed_at: 0,
            note: Note::default(),
            note_published: false,
            note_seq: 0,
            note_tried: 0,
        }
    }

    pub fn campaign(&self) -> Id {
        self.campaign
    }

    pub fn me(&self) -> PlayerId {
        self.me
    }

    pub fn gm(&self) -> PlayerId {
        self.gm
    }

    pub fn view(&self) -> Option<&View> {
        self.view.as_ref()
    }

    pub fn pending(&self) -> &[Pending] {
        &self.pending
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        save(KIND, self)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Replica, ErrorCode> {
        load(KIND, bytes)
    }

    pub fn note(&self) -> &Note {
        &self.note
    }

    /// Grava a nota aqui e, se ela é ou era compartilhada, enfileira a publicação.
    pub fn save_note(
        &self,
        id: Id,
        note: Note,
        now_ms: u64,
    ) -> Result<Transition<Replica>, ErrorCode> {
        let note = note.cleaned();
        let mut next = self.clone();
        next.note = note.clone();
        let mine = self.view.as_ref().map(|view| &view.mine);
        let held = mine.is_some_and(|mine| mine.held.is_some());
        if !note.is_shared() && !self.note_published && !held {
            return Ok(Transition {
                outbound: Vec::new(),
                events: vec![self.changed()],
                next,
            });
        }
        // publicações antigas na fila levariam um texto que já mudou
        next.pending.retain(|p| !is_publication(&p.command));
        // acima do que o mestre já aceitou, mesmo que o relógio daqui esteja atrasado
        let accepted = mine.map_or(0, |mine| mine.seq);
        next.note_seq = now_ms.max(self.note_seq.max(accepted).saturating_add(1));
        next.note_published = note.is_shared();
        let command = note.publication(next.note_seq);
        self.enqueue(next, id, command)
    }

    /// Se o que o mestre guarda da minha nota não é o que a tela diz (publicação atrasada,
    /// remoção, volta à mesa, restauração), publica de novo. Só quando a visão muda e no
    /// máximo uma vez por revisão, para uma recusa não virar um laço.
    fn reconcile_note(&mut self, outbound: &mut Vec<Outbound>) {
        let Some(view) = &self.view else {
            return;
        };
        let wanted = self.note.sharing_among(self.me, self.gm, &view.members);
        let consistent = match (&wanted, &view.mine.held) {
            (None, None) => true,
            (Some(wanted), Some(held)) => wanted == held && view.mine.seq == self.note_seq,
            _ => false,
        };
        let queued = self.pending.iter().any(|p| is_publication(&p.command));
        if consistent || queued || view.revision == self.note_tried || view.mine.seq >= MAX_NOTE_SEQ
        {
            return;
        }
        self.note_tried = view.revision;
        self.note_seq = self.note_seq.max(view.mine.seq).saturating_add(1);
        self.note_published = wanted.is_some();
        // sem destinatário, vai um recolhimento, que não leva texto
        let note = if wanted.is_some() {
            self.note.clone()
        } else {
            Note::default()
        };
        let was_empty = self.pending.is_empty();
        self.pending.push(Pending {
            // único por publicação, sem precisar de sorteio aqui
            id: Id::from_u128(u128::from(self.note_seq)),
            command: note.publication(self.note_seq),
        });
        if was_empty {
            outbound.extend(self.head());
        }
    }

    /// Põe o comando na fila. Só o primeiro dela é enviado: o próximo sai quando ele for
    /// confirmado, para o mestre receber na ordem em que foram feitos.
    pub fn local(&self, id: Id, command: Command) -> Result<Transition<Replica>, ErrorCode> {
        self.enqueue(self.clone(), id, command)
    }

    fn enqueue(
        &self,
        mut next: Replica,
        id: Id,
        command: Command,
    ) -> Result<Transition<Replica>, ErrorCode> {
        // a nota nunca é barrada pela fila cheia: há no máximo uma publicação nela
        let others = next.pending.iter().filter(|p| !is_publication(&p.command));
        if !is_publication(&command) && others.count() >= MAX_PENDING {
            return Err(ErrorCode::Full);
        }
        let message = self.message(Body::Command {
            id,
            command: command.clone(),
        });
        // o que o mestre não conseguiria ler travaria a fila para sempre
        decode(&message.bytes).map_err(|_| ErrorCode::Invalid)?;
        next.pending.push(Pending { id, command });
        // nem entra na fila o que, gravado, não abriria de novo
        Replica::from_bytes(&next.to_bytes()).map_err(|_| ErrorCode::Invalid)?;
        // envia quando o primeiro da fila passou a ser outro
        let head_changed = self.pending.first().map(|p| p.id) != next.pending.first().map(|p| p.id);
        let outbound = if head_changed { next.head() } else { None };
        Ok(Transition {
            outbound: outbound.into_iter().collect(),
            events: vec![self.changed()],
            next,
        })
    }

    /// O transporte avisa que `peer` está alcançável.
    pub fn connected(&self, peer: PlayerId) -> Transition<Replica> {
        let mut transition = Transition::quiet(self.clone());
        if peer == self.gm {
            transition.outbound.push(self.hello());
            transition.outbound.extend(self.head());
        }
        transition
    }

    pub fn receive(&self, from: PlayerId, bytes: &[u8]) -> Result<Transition<Replica>, ErrorCode> {
        if from != self.gm {
            return Err(ErrorCode::Forbidden);
        }
        let envelope = decode(bytes)?;
        if envelope.campaign != self.campaign {
            return Err(ErrorCode::Protocol);
        }
        let revision = self.view.as_ref().map_or(0, |view| view.revision);
        let mut t = Transition::quiet(self.clone());
        match envelope.body {
            Body::View { view } => {
                if view.campaign != self.campaign || view.you != self.me {
                    return Err(ErrorCode::Protocol);
                }
                if view.revision >= revision && view.revision > self.removed_at {
                    t.next.view = Some(view);
                    t.events.push(self.changed());
                    t.next.reconcile_note(&mut t.outbound);
                }
            }
            Body::Delta { delta } => match &self.view {
                Some(_) if delta.revision <= revision => {}
                Some(view) => match patch(view, &delta) {
                    Some(view) => {
                        t.next.view = Some(view);
                        t.events.push(self.changed());
                        t.next.reconcile_note(&mut t.outbound);
                    }
                    None => t.outbound.push(self.hello()),
                },
                None => t.outbound.push(self.hello()),
            },
            Body::Ack { id, error } => {
                if let Some(index) = self.pending.iter().position(|p| p.id == id) {
                    t.next.pending.remove(index);
                    t.events.push(Event::CommandDone {
                        campaign: self.campaign,
                        id,
                        error,
                    });
                    if index == 0 {
                        t.outbound.extend(t.next.head());
                    }
                    // talvez a remoção tenha se perdido: o mestre responde com a situação
                    if error == Some(ErrorCode::NotMember) {
                        t.outbound.push(self.hello());
                    }
                }
            }
            Body::Removed { revision: at } => {
                if at >= revision && at >= self.removed_at {
                    // quem ainda não tinha nada não perdeu nada
                    if self.view.is_some() || !self.pending.is_empty() {
                        t.events.push(Event::Removed {
                            campaign: self.campaign,
                        });
                    }
                    t.next.view = None;
                    t.next.pending.clear();
                    t.next.note_published = false;
                    t.next.note_tried = 0;
                    t.next.removed_at = at;
                }
            }
            Body::Hello { .. }
            | Body::Command { .. }
            | Body::WantImage { .. }
            | Body::Image { .. } => return Err(ErrorCode::Protocol),
        }
        Ok(t)
    }

    fn changed(&self) -> Event {
        Event::Changed {
            campaign: self.campaign,
        }
    }

    fn message(&self, body: Body) -> Outbound {
        Outbound {
            to: self.gm,
            bytes: encode(&Envelope::new(self.campaign, body)),
        }
    }

    fn hello(&self) -> Outbound {
        // a maior revisão que já vi, para um mestre que voltou atrás me alcançar
        let revision = self
            .view
            .as_ref()
            .map_or(self.removed_at, |view| view.revision);
        self.message(Body::Hello { revision })
    }

    fn head(&self) -> Option<Outbound> {
        self.pending.first().map(|p| {
            self.message(Body::Command {
                id: p.id,
                command: p.command.clone(),
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::tests::*;
    use crate::view::{diff, view_for};

    fn new() -> Replica {
        Replica::new(id(100), who(A), who(GM))
    }

    fn feed(r: &Replica, body: Body) -> Transition<Replica> {
        r.receive(who(GM), &encode(&Envelope::new(id(100), body)))
            .unwrap()
    }

    fn sent(t: &Transition<Replica>) -> Vec<Body> {
        t.outbound
            .iter()
            .map(|o| {
                assert_eq!(o.to, who(GM));
                decode(&o.bytes).unwrap().body
            })
            .collect()
    }

    fn cmd(n: u8) -> Body {
        Body::Command {
            id: id(n),
            command: d6(),
        }
    }

    /// Estado, depois uma rolagem, depois outra; e a réplica de A com a primeira visão.
    fn seen() -> (State, State, State, Replica) {
        let s0 = table();
        let s1 = run(&s0, B, d6()).unwrap();
        let s2 = run(&s1, B, d6()).unwrap();
        let r = feed(
            &new(),
            Body::View {
                view: view_for(&s0, who(A)).unwrap(),
            },
        )
        .next;
        (s0, s1, s2, r)
    }

    fn delta(from: &State, to: &State) -> Body {
        let view = |s| view_for(s, who(A)).unwrap();
        Body::Delta {
            delta: diff(&view(from), &view(to)),
        }
    }

    #[test]
    fn sends_one_command_at_a_time_in_order() {
        let first = new().local(id(1), d6()).unwrap();
        assert_eq!(sent(&first), [cmd(1)]);
        let second = first.next.local(id(2), d6()).unwrap();
        assert!(sent(&second).is_empty());
        assert_eq!(second.next.pending().len(), 2);
        let acked = feed(
            &second.next,
            Body::Ack {
                id: id(1),
                error: None,
            },
        );
        assert_eq!(sent(&acked), [cmd(2)]);
        let done = Event::CommandDone {
            campaign: id(100),
            id: id(1),
            error: None,
        };
        assert!(acked.events.contains(&done));
        // confirmação repetida não faz nada
        let again = feed(
            &acked.next,
            Body::Ack {
                id: id(1),
                error: None,
            },
        );
        assert!(again.outbound.is_empty() && again.events.is_empty());
    }

    #[test]
    fn queue_is_limited() {
        let mut r = new();
        for n in 0..MAX_PENDING as u8 {
            r = r.local(id(n), d6()).unwrap().next;
        }
        assert_eq!(r.local(id(250), d6()).err(), Some(ErrorCode::Full));
    }

    #[test]
    fn connecting_to_gm_says_hello_and_resends() {
        let r = new().local(id(1), d6()).unwrap().next;
        assert_eq!(
            sent(&r.connected(who(GM))),
            [Body::Hello { revision: 0 }, cmd(1)]
        );
        assert!(r.connected(who(B)).outbound.is_empty());
    }

    #[test]
    fn command_the_gm_could_not_read_is_refused() {
        // sem isto o primeiro da fila nunca seria confirmado, e a fila travaria
        let huge = Command::ApplyPreset {
            preset: "x".repeat(crate::protocol::MAX_MESSAGE_BYTES),
        };
        assert_eq!(new().local(id(1), huge).err(), Some(ErrorCode::Invalid));
        let mut template = serde_json::json!([]);
        for _ in 0..200 {
            template = serde_json::json!([template]);
        }
        let deep = Command::SetTemplate { template };
        assert_eq!(new().local(id(1), deep).err(), Some(ErrorCode::Invalid));
    }

    #[test]
    fn whatever_is_queued_can_be_loaded_again() {
        // o arquivo gravado aninha o comando um nível a mais que a mensagem
        for depth in 100..140 {
            let mut value = serde_json::json!(1);
            for _ in 0..depth {
                value = serde_json::json!([value]);
            }
            let command = Command::CreateCharacter {
                id: id(5),
                owner: None,
                name: "p".into(),
                fields: [("x".to_string(), value)].into(),
            };
            if let Ok(t) = new().local(id(1), command) {
                assert!(Replica::from_bytes(&t.next.to_bytes()).is_ok(), "{depth}");
            }
        }
    }

    #[test]
    fn removal_of_someone_with_nothing_to_lose_is_silent() {
        let t = feed(&new(), Body::Removed { revision: 3 });
        assert!(t.events.is_empty());
    }

    #[test]
    fn only_the_gm_is_heard() {
        let bytes = encode(&Envelope::new(id(100), Body::Removed { revision: 9 }));
        assert_eq!(
            new().receive(who(B), &bytes).err(),
            Some(ErrorCode::Forbidden)
        );
    }

    #[test]
    fn refuses_foreign_or_misdirected_messages() {
        let other = encode(&Envelope::new(id(1), Body::Removed { revision: 9 }));
        assert_eq!(
            new().receive(who(GM), &other).err(),
            Some(ErrorCode::Protocol)
        );
        let view = view_for(&table(), who(B)).unwrap();
        for body in [Body::View { view }, Body::Hello { revision: 0 }, cmd(1)] {
            let bytes = encode(&Envelope::new(id(100), body));
            assert_eq!(
                new().receive(who(GM), &bytes).err(),
                Some(ErrorCode::Protocol)
            );
        }
    }

    #[test]
    fn older_view_and_delta_are_ignored() {
        let (s0, s1, s2, r) = seen();
        let r = feed(&r, delta(&s0, &s1)).next;
        let r = feed(&r, delta(&s1, &s2)).next;
        let old_view = Body::View {
            view: view_for(&s0, who(A)).unwrap(),
        };
        for body in [old_view, delta(&s0, &s1)] {
            let t = feed(&r, body);
            assert_eq!(t.next, r);
            assert!(t.outbound.is_empty());
        }
    }

    #[test]
    fn gap_asks_for_everything() {
        let (_, s1, s2, r) = seen();
        let t = feed(&r, delta(&s1, &s2));
        assert_eq!(t.next, r);
        let revision = r.view().unwrap().revision;
        assert_eq!(sent(&t), [Body::Hello { revision }]);
    }

    #[test]
    fn removal_erases_view_and_queue_and_stale_view_stays_out() {
        let (s0, s1, _, r) = seen();
        let r = r.local(id(1), d6()).unwrap().next;
        let t = feed(
            &r,
            Body::Removed {
                revision: s1.revision,
            },
        );
        assert!(t.next.view().is_none() && t.next.pending().is_empty());
        assert!(t.events.contains(&Event::Removed { campaign: id(100) }));
        // visão antiga atrasada não traz os dados de volta
        let late = feed(
            &t.next,
            Body::View {
                view: view_for(&s0, who(A)).unwrap(),
            },
        );
        assert!(late.next.view().is_none());
    }

    #[test]
    fn old_removal_is_ignored() {
        let (_, _, _, r) = seen();
        assert_eq!(feed(&r, Body::Removed { revision: 1 }).next, r);
    }

    #[test]
    fn pending_survives_roundtrip() {
        let (_, _, _, r) = seen();
        let r = r.local(id(1), d6()).unwrap().next;
        assert_eq!(Replica::from_bytes(&r.to_bytes()).unwrap(), r);
        assert_eq!(Replica::from_bytes(b"{}").err(), Some(ErrorCode::Protocol));
    }
}
