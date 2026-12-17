use avatar_adapters::archive::SqliteArchive;
use avatar_transcript::archive::line::SpeakerSource;
use avatar_transcript::archive::utterance::{HeardUtterance, VoiceKind};

use super::speakers::{attributed, resolved};
use super::{Outcome, cover, heard_by, open_temp};

fn voice(label: &str, second: f64) -> HeardUtterance {
    heard_by(second, label, VoiceKind::Cluster)
}

fn captioned(archive: &SqliteArchive, label: &str, names: &[&str]) -> Outcome {
    for (index, name) in names.iter().enumerate() {
        let second = 10.0 * (f64::from(u32::try_from(index)?) + 1.0);
        attributed(archive, &voice(label, second), Some(name))?;
    }
    Ok(())
}

#[test]
fn the_majority_caption_name_of_a_voice_names_its_unattributed_lines() -> Outcome {
    let (_directory, archive) = open_temp()?;
    cover(&archive, 0.0, 100.0)?;
    captioned(&archive, "Speaker 1", &["Ana", "Ana", "Bob"])?;
    let line = attributed(&archive, &voice("Speaker 1", 40.0), None)?;
    assert_eq!(
        resolved(&line),
        (Some("Ana"), Some(SpeakerSource::CaptionsByVoice))
    );
    Ok(())
}

#[test]
fn a_tie_between_caption_names_falls_back_to_the_voice_label() -> Outcome {
    let (_directory, archive) = open_temp()?;
    cover(&archive, 0.0, 100.0)?;
    captioned(&archive, "Speaker 2", &["Ana", "Bob"])?;
    let line = attributed(&archive, &voice("Speaker 2", 30.0), None)?;
    assert_eq!(
        resolved(&line),
        (Some("Speaker 2"), Some(SpeakerSource::VoiceLabel))
    );
    Ok(())
}

#[test]
fn caption_names_of_another_meeting_do_not_name_a_voice() -> Outcome {
    let (_directory, archive) = open_temp()?;
    cover(&archive, 0.0, 100.0)?;
    cover(&archive, 200.0, 300.0)?;
    captioned(&archive, "Speaker 1", &["Ana"])?;
    let line = attributed(&archive, &voice("Speaker 1", 210.0), None)?;
    assert_eq!(
        resolved(&line),
        (Some("Speaker 1"), Some(SpeakerSource::VoiceLabel))
    );
    Ok(())
}
