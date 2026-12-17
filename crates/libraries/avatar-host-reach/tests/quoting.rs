use avatar_host_reach::{join, quote};
use proptest::prelude::*;

#[test]
fn the_empty_word_is_two_single_quotes() {
    assert_eq!(quote(""), "''");
}

#[test]
fn a_word_of_safe_characters_is_left_as_it_is() {
    assert_eq!(quote("aZ09@%+=:,./-_"), "aZ09@%+=:,./-_");
}

#[test]
fn an_embedded_single_quote_is_closed_escaped_and_reopened() {
    assert_eq!(quote("it's"), "'it'\"'\"'s'");
}

#[test]
fn a_word_with_a_space_is_wrapped() {
    assert_eq!(quote("a b"), "'a b'");
}

#[test]
fn join_separates_quoted_words_with_one_space() {
    let words = ["a b", "c", ""].map(str::to_owned);
    assert_eq!(join(&words), "'a b' c ''");
}

proptest! {
    #[test]
    fn a_shell_splits_the_joined_words_back_into_the_words(
        words in prop::collection::vec("[^\\x00]*", 0..6),
    ) {
        prop_assert_eq!(shlex::split(&join(&words)), Some(words));
    }
}
