use avatar_routing::hearing::everyone::addresses_everyone;

#[test]
fn a_turn_opening_with_the_group_word_addresses_everyone() {
    assert!(addresses_everyone("Guys, come back here"));
}

#[test]
fn a_turn_ending_with_the_group_word_addresses_everyone() {
    assert!(addresses_everyone("Come back here, guys."));
}

#[test]
fn a_greeting_before_the_group_word_still_addresses_everyone() {
    assert!(addresses_everyone("Hey everyone, let's start"));
}

#[test]
fn the_portuguese_group_words_address_everyone() {
    assert!(addresses_everyone("Pessoal, vamos dormir"));
    assert!(addresses_everyone("Vamos dormir, galera"));
}

#[test]
fn a_group_word_inside_a_sentence_addresses_nobody_in_particular() {
    assert!(!addresses_everyone("I told the guys at work about it"));
}

#[test]
fn a_turn_without_a_group_word_addresses_nobody_in_particular() {
    assert!(!addresses_everyone("Rearrange the windows"));
}
