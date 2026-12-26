use avatar_adapters::archive::SqliteArchive;
use avatar_transcript::archive::error::ArchiveResult;
use avatar_transcript::archive::line::{Line, SpeakerSource};
use avatar_transcript::archive::ports::{ArchiveReader, MeetingRecorder};
use avatar_transcript::archive::query::MeetingChoice;

use crate::{Outcome, cover, open_temp};

fn said(meeting: i64, started_at: f64, text: &str) -> Line {
    Line {
        started_at,
        ended_at: started_at + 1.0,
        source: "meeting".to_owned(),
        text: text.to_owned(),
        speaker: Some("Ada".to_owned()),
        speaker_source: Some(SpeakerSource::CaptionsByVoice),
        meeting: Some(meeting),
        ..Line::default()
    }
}

fn write_twice(archive: &SqliteArchive, meeting: i64) -> ArchiveResult<Vec<Line>> {
    archive.keep_final_lines(meeting, &[said(meeting, 310.0, "draft")])?;
    let rewritten = [
        said(meeting, 330.0, "later"),
        said(meeting, 320.0, "earlier"),
    ];
    archive.keep_final_lines(meeting, &rewritten)?;
    archive.final_lines(MeetingChoice::Latest)
}

#[test]
fn a_final_line_keeps_how_its_speaker_was_known() -> Outcome {
    let (_directory, archive) = open_temp()?;
    let meeting = cover(&archive, 300.0, 400.0)?;
    let source = write_twice(&archive, meeting)?[0].speaker_source;
    assert_eq!(source, Some(SpeakerSource::CaptionsByVoice));
    Ok(())
}

#[test]
fn a_final_transcript_replaces_only_that_meetings_earlier_one() -> Outcome {
    let (_directory, archive) = open_temp()?;
    let first = cover(&archive, 100.0, 200.0)?;
    let second = cover(&archive, 300.0, 400.0)?;
    archive.keep_final_lines(first, &[said(first, 110.0, "other")])?;
    let latest = write_twice(&archive, second)?;
    let texts: Vec<&str> = latest.iter().map(|line| line.text.as_str()).collect();
    assert_eq!(texts, ["earlier", "later"]);
    assert_eq!(archive.final_lines(MeetingChoice::Id(first))?.len(), 1);
    Ok(())
}
