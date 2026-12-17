#[cfg(test)]
mod limit_tests;
mod moment;
mod record;
#[cfg(test)]
mod rendering_tests;
#[cfg(test)]
mod tests;

use std::io::{self, ErrorKind, Write};
use std::process::ExitCode;

use avatar_adapters::archive::{SqliteArchive, default_path};
use avatar_transcript::archive::line::Line;
use avatar_transcript::archive::ports::ArchiveReader;
use avatar_transcript::archive::query::{MeetingChoice, Query};
use clap::Args;
use jiff::Timestamp;

use self::moment::Moment;

#[derive(Args)]
pub(crate) struct TranscriptOptions {
    #[arg(
        long,
        help = "Only lines from this RFC 3339 timestamp or span ago (90m, 2h, 7d)"
    )]
    since: Option<Moment>,
    #[arg(
        long,
        help = "Only lines up to this RFC 3339 timestamp or span ago (90m, 2h, 7d)"
    )]
    until: Option<Moment>,
    #[arg(long, value_parser = parse_meeting, help = "Only lines of a meeting: its id or latest")]
    meeting: Option<MeetingChoice>,
    #[arg(long, help = "Only lines of this speaker, ignoring case")]
    speaker: Option<String>,
    #[arg(long, help = "Only lines from this source, such as room or meeting")]
    source: Option<String>,
    #[arg(long, help = "Only lines containing every word of this text")]
    search: Option<String>,
    #[arg(
        long,
        help = "Return at most this many of the latest lines; without it a selection bounded by --meeting, --since or --until is unlimited and any other keeps the latest 200"
    )]
    limit: Option<usize>,
}

const DEFAULT_LATEST_LINES: usize = 200;

fn parse_meeting(text: &str) -> Result<MeetingChoice, String> {
    match text {
        "latest" => Ok(MeetingChoice::Latest),
        other => other
            .parse()
            .map(MeetingChoice::Id)
            .map_err(|_| format!("expected a meeting id or latest, got {other:?}")),
    }
}

impl TranscriptOptions {
    fn resolved_limit(&self) -> Option<usize> {
        let bounded = self.meeting.is_some() || self.since.is_some() || self.until.is_some();
        match self.limit {
            None if bounded => None,
            None => Some(DEFAULT_LATEST_LINES),
            explicit => explicit,
        }
    }

    fn query(&self, now: Timestamp) -> io::Result<Query> {
        Ok(Query {
            since: self.since.map(|moment| seconds(moment, now)).transpose()?,
            until: self.until.map(|moment| seconds(moment, now)).transpose()?,
            meeting: self.meeting,
            speaker: self.speaker.clone(),
            source: self.source.clone(),
            search: self.search.clone(),
            limit: self.resolved_limit(),
        })
    }
}

fn seconds(moment: Moment, now: Timestamp) -> io::Result<f64> {
    let timestamp = moment.resolve(now)?;
    Ok(timestamp.as_duration().as_secs_f64())
}

pub(crate) fn run(options: &TranscriptOptions) -> io::Result<ExitCode> {
    let path = default_path();
    if !path.exists() {
        return Ok(ExitCode::SUCCESS);
    }
    let query = options.query(Timestamp::now())?;
    let lines = SqliteArchive::open(&path)?.lines(&query)?;
    match write_lines(&lines) {
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(ExitCode::SUCCESS),
        outcome => outcome.map(|()| ExitCode::SUCCESS),
    }
}

fn write_lines(lines: &[Line]) -> io::Result<()> {
    let mut output = io::stdout().lock();
    for line in lines {
        writeln!(output, "{}", record::render(line)?)?;
    }
    Ok(())
}
