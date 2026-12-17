use avatar_transcript::archive::ports::{ArchiveReader, UtteranceKeeper};
use avatar_transcript::archive::query::Query;
use avatar_transcript::archive::utterance::VoiceKind;
use proptest::prelude::*;

use super::{everything, heard_by, open_temp};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn the_speaker_filter_ignores_case(name in "[a-zA-Zéãçü]{1,10}") {
        let (_directory, archive) = open_temp()?;
        archive.keep(&heard_by(1.0, &name, VoiceKind::Enrolled))?;
        archive.keep(&heard_by(2.0, "Someone Else", VoiceKind::Enrolled))?;
        for spelling in [name.to_uppercase(), name.to_lowercase()] {
            let query = Query { speaker: Some(spelling), ..everything() };
            let lines = archive.lines(&query)?;
            prop_assert_eq!(lines.len(), 1);
            prop_assert_eq!(lines[0].speaker.as_deref(), Some(name.as_str()));
        }
    }
}
