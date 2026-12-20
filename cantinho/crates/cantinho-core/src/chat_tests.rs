//! Chat da mesa: o que vale, quem vê e o que se guarda.

use crate::{
    authority::{Authority, Backup},
    command::{tests::*, Command},
    env::{Env, FixedEntropy},
    error::ErrorCode,
    map::ImageRef,
    state::{Music, State, CHAT_COLORS, GM_CHAT_COLOR, MAX_CHAT},
    view::{diff, patch, view_for},
};

fn say(text: &str, to: Option<u8>) -> Command {
    Command::Say {
        text: text.into(),
        to: to.map(who),
        image: None,
        spoiler: false,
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
fn a_color_change_reaches_every_view_and_survives_reopening() {
    let start = table();
    let changed = run(&start, A, Command::SetChatColor { color: 8 }).unwrap();
    let saved = Authority::new(changed).to_bytes();
    let reopened = Authority::from_bytes(&saved).unwrap();
    for who_sees in [GM, A, B] {
        let before = view_for(&start, who(who_sees)).unwrap();
        let after = view_for(reopened.state(), who(who_sees)).unwrap();
        assert_eq!(after.members[&who(A)].chat_color, Some(8));
        assert_eq!(after.members[&who(B)], before.members[&who(B)]);
        assert_eq!(patch(&before, &diff(&before, &after)), Some(after));
    }
}

#[test]
fn a_legacy_campaign_keeps_its_colors_despite_members_joining_and_leaving() {
    let mut old = serde_json::to_value(Authority::new(table())).unwrap();
    for member in old["state"]["members"]
        .as_object_mut()
        .unwrap()
        .values_mut()
    {
        member.as_object_mut().unwrap().remove("chat_color");
    }
    let reopened = Authority::from_bytes(&crate::protocol::save("authority", &old)).unwrap();
    let start = reopened.state();
    assert_eq!(start.members[&who(GM)].chat_color, Some(GM_CHAT_COLOR));
    assert_eq!(start.members[&who(A)].chat_color, Some(0));
    assert_eq!(start.members[&who(B)].chat_color, Some(1));
    let joined = run(
        start,
        GM,
        Command::AddMember {
            player: who(0),
            name: "Lia".into(),
        },
    )
    .unwrap();
    assert_eq!(joined.members[&who(0)].chat_color, Some(2));
    let left = run(&joined, A, Command::Leave).unwrap();
    assert_eq!(left.members[&who(B)].chat_color, Some(1));
    assert_eq!(left.members[&who(0)].chat_color, Some(2));
}

#[test]
fn colors_are_exclusive_and_only_the_gm_can_use_gold() {
    let picked = run(&table(), GM, Command::SetChatColor { color: 19 }).unwrap();
    assert_eq!(picked.members[&who(GM)].chat_color, Some(19));
    for color in [19, GM_CHAT_COLOR, CHAT_COLORS, u8::MAX] {
        assert_eq!(
            run(&picked, A, Command::SetChatColor { color }),
            Err(ErrorCode::Invalid)
        );
    }
    let restored = run(
        &picked,
        GM,
        Command::SetChatColor {
            color: GM_CHAT_COLOR,
        },
    )
    .unwrap();
    assert_eq!(restored.members[&who(GM)].chat_color, Some(GM_CHAT_COLOR));
    assert_eq!(
        run(&picked, STRANGER, Command::SetChatColor { color: 4 }),
        Err(ErrorCode::NotMember)
    );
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
        spoiler: false,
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

#[test]
fn a_portrait_is_set_only_by_who_plays_the_sheet_and_reaches_who_sees_it() {
    let s = table();
    let id = *s
        .characters
        .iter()
        .find(|(_, c)| c.owner == who(A))
        .unwrap()
        .0;
    let set = Command::SetPortrait {
        id,
        image: Some(picture()),
    };
    assert_eq!(run(&s, B, set.clone()), Err(ErrorCode::Forbidden));
    let s = run(&s, A, set).unwrap();
    assert!(view_for(&s, who(A))
        .unwrap()
        .images()
        .contains(picture().hash.as_str()));
    assert!(Authority::new(s).images().contains(&picture().hash));
}

#[test]
fn only_the_gm_plays_music_and_pausing_keeps_the_position() {
    let play = |video: &str, playing| Command::SetMusic {
        video: video.into(),
        playing,
    };
    assert_eq!(
        run(&table(), A, play("dQw4w9WgXcQ", true)),
        Err(ErrorCode::Forbidden)
    );
    assert_eq!(
        run(&table(), GM, play("a&autoplay=1", true)),
        Err(ErrorCode::Invalid)
    );
    let s = run(&table(), GM, play("dQw4w9WgXcQ", true)).unwrap();
    assert_eq!(view_for(&s, who(A)).unwrap().music, s.music);
    let mut later = s.music.clone();
    later = later.set("dQw4w9WgXcQ", false, later.since + 42_000);
    assert_eq!((later.position, later.playing), (42, false));
    assert_eq!(later.set("", true, 0), Music::default());
}
