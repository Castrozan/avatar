use avatar_adapters::archive::SqliteArchive;
use avatar_transcript::archive::error::ArchiveResult;
use avatar_transcript::archive::line::{Line, SpeakerSource};
use avatar_transcript::archive::ports::{
    ArchiveReader, Attribution, MeetingRecorder, UtteranceKeeper,
};
use avatar_transcript::archive::utterance::{HeardUtterance, VoiceKind};

use super::{Outcome, everything, heard, heard_by, open_temp};

fn attribute_as(archive: &SqliteArchive, id: i64, speaker: Option<&str>) -> ArchiveResult<()> {
    let speaker = speaker.map(str::to_owned);
    archive.attribute(&Attribution {
        utterance_id: id,
        speaker,
        audience: None,
    })
}

pub(crate) fn attributed(
    archive: &SqliteArchive,
    utterance: &HeardUtterance,
    speaker: Option<&str>,
) -> Result<Line, Box<dyn std::error::Error>> {
    let id = archive.keep(utterance)?;
    attribute_as(archive, id, speaker)?;
    let lines = archive.lines(&everything())?;
    lines
        .into_iter()
        .find(|line| line.id == id)
        .ok_or_else(|| "line missing".into())
}

pub(crate) fn resolved(line: &Line) -> (Option<&str>, Option<SpeakerSource>) {
    (line.speaker.as_deref(), line.speaker_source)
}

#[test]
fn an_enrolled_voice_outranks_a_caption_name() -> Outcome {
    let (_directory, archive) = open_temp()?;
    let voice = heard_by(1.0, "Lucas", VoiceKind::Enrolled);
    let line = attributed(&archive, &voice, Some("Other"))?;
    assert_eq!(resolved(&line), (Some("Lucas"), Some(SpeakerSource::Voice)));
    Ok(())
}

#[test]
fn a_caption_name_outranks_a_cluster_label() -> Outcome {
    let (_directory, archive) = open_temp()?;
    let voice = heard_by(1.0, "Speaker 1", VoiceKind::Cluster);
    let line = attributed(&archive, &voice, Some("Ana"))?;
    assert_eq!(
        resolved(&line),
        (Some("Ana"), Some(SpeakerSource::Captions))
    );
    Ok(())
}

#[test]
fn a_cluster_label_outside_any_meeting_names_the_line() -> Outcome {
    let (_directory, archive) = open_temp()?;
    let voice = heard_by(1.0, "Speaker 3", VoiceKind::Cluster);
    let line = attributed(&archive, &voice, None)?;
    assert_eq!(
        resolved(&line),
        (Some("Speaker 3"), Some(SpeakerSource::VoiceLabel))
    );
    Ok(())
}

#[test]
fn a_line_nobody_names_has_no_speaker() -> Outcome {
    let (_directory, archive) = open_temp()?;
    let line = attributed(&archive, &heard(1.0, "words"), None)?;
    assert_eq!(resolved(&line), (None, None));
    Ok(())
}
