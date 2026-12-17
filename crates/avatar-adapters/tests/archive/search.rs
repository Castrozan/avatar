use avatar_transcript::archive::ports::{ArchiveReader, UtteranceKeeper};
use avatar_transcript::archive::query::Query;
use proptest::prelude::*;

use super::{Outcome, heard, open_temp, texts};

const LETTERS: [(&str, &str); 6] = [
    ("é", "e"),
    ("ã", "a"),
    ("ç", "c"),
    ("ü", "u"),
    ("x", "x"),
    ("q", "q"),
];

fn searching(text: &str) -> Query {
    Query {
        search: Some(text.to_owned()),
        ..Query::last(1000)
    }
}

fn accented_word() -> impl Strategy<Value = (String, String)> {
    let letters = prop::sample::select(LETTERS.to_vec());
    let word = proptest::collection::vec(letters, 1..8);
    word.prop_map(|pairs| {
        let (accented, plain): (Vec<_>, Vec<_>) = pairs.into_iter().unzip();
        (accented.concat(), plain.concat())
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn any_word_of_a_kept_text_finds_it_ignoring_case_and_diacritics(
        words in proptest::collection::vec(accented_word(), 1..6),
        pick in any::<prop::sample::Index>(),
    ) {
        let (_directory, archive) = open_temp()?;
        let spoken: Vec<&str> = words.iter().map(|(accented, _)| accented.as_str()).collect();
        let text = spoken.join(" ");
        archive.keep(&heard(1.0, &text))?;
        archive.keep(&heard(2.0, "nothing relevant"))?;
        let (accented, plain) = pick.get(&words);
        for term in [accented.to_uppercase(), plain.to_uppercase(), plain.clone()] {
            let lines = archive.lines(&searching(&term))?;
            prop_assert_eq!(texts(&lines), vec![text.as_str()]);
        }
    }

    #[test]
    fn arbitrary_query_strings_never_error(search in ".{0,40}") {
        let (_directory, archive) = open_temp()?;
        archive.keep(&heard(1.0, "hello world"))?;
        prop_assert!(archive.lines(&searching(&search)).is_ok());
    }
}

#[test]
fn every_term_of_the_search_must_match() -> Outcome {
    let (_directory, archive) = open_temp()?;
    archive.keep(&heard(1.0, "alpha beta"))?;
    archive.keep(&heard(2.0, "alpha gamma"))?;
    let lines = archive.lines(&searching("beta   alpha"))?;
    assert_eq!(texts(&lines), ["alpha beta"]);
    Ok(())
}

#[test]
fn syntax_characters_are_searched_as_text() -> Outcome {
    let (_directory, archive) = open_temp()?;
    archive.keep(&heard(1.0, "say \"hello\" now"))?;
    let operators = archive.lines(&searching("\"hello\" OR (NEAR"))?;
    let quoted = archive.lines(&searching("\"hello\""))?;
    assert!(operators.is_empty());
    assert_eq!(texts(&quoted), ["say \"hello\" now"]);
    Ok(())
}
