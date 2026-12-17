use avatar_adapters::archive::SqliteArchive;
use avatar_transcript::archive::error::ArchiveResult;
use avatar_transcript::archive::ports::{
    ArchiveReader, Attribution, Capture, MeetingRecorder, UtteranceKeeper,
};

use super::{Outcome, cover, everything, heard, keep_at, open_temp};

fn named(utterance_id: i64, speaker: &str) -> Attribution {
    Attribution {
        utterance_id,
        speaker: Some(speaker.to_owned()),
        audience: Some("everyone".to_owned()),
    }
}

#[test]
fn utterances_after_a_cursor_are_returned_by_id_within_the_window() -> Outcome {
    let (_directory, archive) = open_temp()?;
    let ids = keep_at(&archive, &[5.0, 15.0, 25.0, 35.0])?;
    let kept = archive.utterances_after(ids[0], 10.0, 30.0)?;
    let returned: Vec<i64> = kept.iter().map(|utterance| utterance.id).collect();
    assert_eq!(returned, [ids[1], ids[2]]);
    assert_eq!(kept[0].heard, heard(15.0, "words"));
    Ok(())
}

#[test]
fn moving_heard_until_widens_the_meeting_window() -> Outcome {
    let (_directory, archive) = open_temp()?;
    let meeting = archive.open_meeting(10.0, Some("Standup"), Some("meet"))?;
    archive.keep(&heard(50.0, "later"))?;
    assert_eq!(archive.lines(&everything())?[0].meeting, None);
    archive.move_heard_until(meeting, 60.0)?;
    assert_eq!(archive.lines(&everything())?[0].meeting, Some(meeting));
    let listed = &archive.meetings(10)?[0];
    assert_eq!(listed.title.as_deref(), Some("Standup"));
    assert_eq!(listed.application.as_deref(), Some("meet"));
    Ok(())
}

fn open_meetings(archive: &SqliteArchive, seconds: &[f64]) -> ArchiveResult<Vec<i64>> {
    let opened = seconds
        .iter()
        .map(|second| archive.open_meeting(*second, None, None));
    opened.collect()
}

#[test]
fn meetings_list_the_last_ones_in_ascending_order() -> Outcome {
    let (_directory, archive) = open_temp()?;
    let ids = open_meetings(&archive, &[3.0, 1.0, 2.0])?;
    let listed: Vec<i64> = archive
        .meetings(2)?
        .iter()
        .map(|meeting| meeting.id)
        .collect();
    assert_eq!(listed, [ids[2], ids[0]]);
    Ok(())
}

#[test]
fn an_attribution_can_be_replaced() -> Outcome {
    let (_directory, archive) = open_temp()?;
    let utterance_id = archive.keep(&heard(1.0, "words"))?;
    archive.attribute(&named(utterance_id, "Ana"))?;
    archive.attribute(&named(utterance_id, "Bob"))?;
    let line = &archive.lines(&everything())?[0];
    assert_eq!(line.speaker.as_deref(), Some("Bob"));
    assert_eq!(line.audience.as_deref(), Some("everyone"));
    Ok(())
}

fn capture(meeting_id: i64, taken_at: f64, file: &str) -> Capture {
    Capture {
        meeting_id,
        taken_at,
        file: file.to_owned(),
        presenter: Some("Ana".to_owned()),
    }
}

fn record_at(archive: &SqliteArchive, meeting: i64, entries: &[(f64, &str)]) -> ArchiveResult<()> {
    let captures = entries
        .iter()
        .map(|(taken_at, file)| capture(meeting, *taken_at, file));
    captures
        .into_iter()
        .try_for_each(|kept| archive.record_capture(&kept))
}

fn files(captures: Vec<Capture>) -> Vec<String> {
    captures.into_iter().map(|kept| kept.file).collect()
}

#[test]
fn captures_of_a_meeting_come_back_by_time_and_only_for_that_meeting() -> Outcome {
    let (_directory, archive) = open_temp()?;
    let meeting = cover(&archive, 0.0, 10.0)?;
    let other = cover(&archive, 20.0, 30.0)?;
    record_at(&archive, meeting, &[(5.0, "b.png"), (2.0, "a.png")])?;
    record_at(&archive, other, &[(25.0, "c.png")])?;
    assert_eq!(files(archive.captures(meeting)?), ["a.png", "b.png"]);
    assert_eq!(archive.captures(other)?, [capture(other, 25.0, "c.png")]);
    Ok(())
}
