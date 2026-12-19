//! Chat da mesa: o que vale, quem vê e o que se guarda.

use crate::{
    authority::{Authority, Backup},
    command::{tests::*, Command},
    env::{Env, FixedEntropy},
    error::ErrorCode,
    map::ImageRef,
    state::{State, MAX_CHAT},
    view::{diff, patch, view_for},
};

fn say(text: &str, to: Option<u8>) -> Command {
    Command::Say {
        text: text.into(),
        to: to.map(who),
        image: None,
    }
}

fn picture() -> ImageRef {
    ImageRef {
        hash: "a".repeat(64),
        width: 8,
        height: 8,
    }
}

fn read(state: &State, by: u8) -> Vec<String> {
    let view = view_for(state, who(by)).unwrap();
    view.chat.into_iter().map(|m| m.text).collect()
}

#[test]
fn everyone_reads_the_table_and_only_two_read_a_whisper() {
    let s = run(&table(), A, say(" oi ", None)).unwrap();
    let s = run(&s, A, say("psiu", Some(B))).unwrap();
    assert_eq!(read(&s, A), ["oi", "psiu"]);
    assert_eq!(read(&s, B), ["oi", "psiu"]);
    assert_eq!(read(&s, GM), ["oi"]);
    let message = view_for(&s, who(B)).unwrap().chat[1].clone();
    assert_eq!((message.from, message.from_name.as_str()), (who(A), "Ana"));
    assert_eq!(message.to, Some(who(B)));
}

#[test]
fn empty_or_misaddressed_messages_are_refused() {
    for command in [
        say("   ", None),
        say("oi", Some(A)),
        say("oi", Some(STRANGER)),
    ] {
        assert_eq!(run(&table(), A, command), Err(ErrorCode::Invalid));
    }
}

#[test]
fn a_picture_needs_no_text_and_is_needed_only_by_who_reads_it() {
    let command = Command::Say {
        text: String::new(),
        to: Some(who(B)),
        image: Some(picture()),
    };
    let s = run(&table(), A, command).unwrap();
    let images = |by| view_for(&s, who(by)).unwrap().images().len();
    assert_eq!((images(A), images(B), images(GM)), (1, 1, 0));
    // o mestre a guarda para entregar, mesmo sem a ver
    assert!(Authority::new(s).images().contains(&picture().hash));
}

#[test]
fn only_the_latest_messages_stay_and_the_delta_follows() {
    let mut s = table();
    for n in 0..MAX_CHAT {
        s = run(&s, A, say(&n.to_string(), None)).unwrap();
    }
    let before = view_for(&s, who(B)).unwrap();
    let after_state = run(&s, A, say("última", None)).unwrap();
    let after = view_for(&after_state, who(B)).unwrap();
    assert_eq!(after.chat.len(), MAX_CHAT);
    assert_eq!(after.chat[0].text, "1");
    assert_eq!(patch(&before, &diff(&before, &after)), Some(after));
}

#[test]
fn a_backup_does_not_carry_whispers_between_players() {
    let s = run(&table(), A, say("mesa", None)).unwrap();
    let s = run(&s, A, say("para o mestre", Some(GM))).unwrap();
    let s = run(&s, A, say("segredo", Some(B))).unwrap();
    let backup = Authority::new(s).backup();
    let text = String::from_utf8(backup.clone()).unwrap();
    assert!(!text.contains("segredo"));
    let mut entropy = FixedEntropy(1);
    let mut env = Env {
        now_ms: 2000,
        entropy: &mut entropy,
    };
    let restored = Authority::restore(Backup::read(&backup, who(GM)).unwrap(), None, &mut env);
    assert_eq!(read(restored.next.state(), GM), ["mesa", "para o mestre"]);
}
