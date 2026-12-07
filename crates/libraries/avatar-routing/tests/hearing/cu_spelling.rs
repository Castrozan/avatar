use avatar_routing::hearing::wake_phrase::{
    addressed_session, named_in_turn, sessions_heard_anywhere, vocative_session,
};
use avatar_routing::names::session::Session;
use avatar_routing::names::vocabulary::Vocabulary;

const ORDINARY_WORDS: &str = "the and tell wake check build yesterday ok hey ku";

fn session(servant: &str, pane: &str) -> Session {
    Session {
        servant: servant.to_owned(),
        pane: pane.to_owned(),
        host: None,
    }
}

fn roster() -> Vec<Session> {
    vec![
        session("Cu Chulainn (Caster)", "p-cu"),
        session("Hassan-i-Sabbah", "p-hassan"),
    ]
}

fn vocabulary() -> Vocabulary {
    ORDINARY_WORDS
        .split_whitespace()
        .enumerate()
        .map(|(rank, word)| (word.to_owned(), rank))
        .collect()
}

fn panes(sessions: Vec<Session>) -> Vec<String> {
    sessions.into_iter().map(|session| session.pane).collect()
}

#[test]
fn greeting_with_the_k_spelling_wakes_cu() {
    let found = addressed_session("Hey Ku, move the window", &roster(), Some(&vocabulary()));
    let woken = found.map(|wake| (wake.session.pane, wake.message));
    let expected = ("p-cu".to_owned(), "move the window".to_owned());
    assert_eq!(woken, Some(expected));
}

#[test]
fn greeting_with_the_c_spelling_still_wakes_cu() {
    let found = addressed_session("Hey Cu, move the window", &roster(), Some(&vocabulary()));
    assert_eq!(found.map(|wake| wake.session.pane).as_deref(), Some("p-cu"));
}

#[test]
fn naming_in_the_middle_of_a_conversation_reaches_cu() {
    let found = named_in_turn(
        "Okay. Hey, Ku, uh, I need you",
        &roster(),
        Some(&vocabulary()),
    );
    assert_eq!(found.map(|wake| wake.session.pane).as_deref(), Some("p-cu"));
}

#[test]
fn calling_ku_as_a_vocative_reaches_cu() {
    let vocative = vocative_session(
        "Ku, can you check the build?",
        &roster(),
        Some(&vocabulary()),
    );
    assert_eq!(
        vocative.map(|session| session.pane).as_deref(),
        Some("p-cu")
    );
}

#[test]
fn the_k_spelling_is_heard_anywhere_in_the_sentence() {
    let text = "Hey Hassan, tell Ku to wait";
    let heard = sessions_heard_anywhere(text, &roster(), Some(&vocabulary()));
    assert_eq!(panes(heard), ["p-hassan", "p-cu"]);
}
