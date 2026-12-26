use avatar_seat::meetings::recording::attribution::{CaptionMatcher, Sighting};
use avatar_seat::meetings::recording::turns::split_by_speaker;
use avatar_seat::meetings::recording::words::normalized_words;
use proptest::prelude::*;

const ANA: &str = "Bruno, você terminou o relatório de vendas?";
const BRUNO: &str = "Terminei ontem, só falta revisar a planilha.";

fn captioned(speaker: &str, text: &str, time: f64) -> Sighting {
    Sighting {
        time,
        speaker: speaker.to_owned(),
        text: text.to_owned(),
    }
}

#[test]
fn a_line_holding_two_people_splits_where_the_captions_change_speaker() {
    let mut matcher = CaptionMatcher::default();
    matcher.record(captioned(
        "Ana",
        "bruno você terminou o relatório de vendas",
        104.0,
    ));
    matcher.record(captioned(
        "Bruno",
        "terminei ontem só falta a planilha",
        108.0,
    ));
    let turns = matcher.turns_in(&format!("{ANA} {BRUNO}"), 100.0, 107.0);
    assert_eq!(turns, [ANA, BRUNO]);
}

proptest! {
    #[test]
    fn splitting_keeps_every_word_in_order(
        text in "[a-d]{1,2}[.?]?( [a-d]{1,2}[.?]?){0,20}",
        captions in proptest::collection::vec("[a-d]{1,2}( [a-d]{1,2}){0,6}", 0..4),
    ) {
        let speakers: Vec<_> = captions.iter().map(|caption| normalized_words(caption)).collect();
        prop_assert_eq!(split_by_speaker(&text, &speakers).join(" "), text);
    }

    #[test]
    fn one_speakers_words_stay_whole(text in "[a-m]{2,5}( [a-m]{2,5}){0,12}", other in "[n-z]{2,5}") {
        let speakers = [normalized_words(&text), normalized_words(&other)];
        prop_assert_eq!(split_by_speaker(&text, &speakers), [text]);
    }
}
