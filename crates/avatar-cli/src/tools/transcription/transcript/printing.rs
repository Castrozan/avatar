use std::io::{self, ErrorKind, Write};
use std::process::ExitCode;

use avatar_adapters::archive::{SqliteArchive, default_path};
use avatar_transcript::archive::line::Line;
use avatar_transcript::archive::ports::ArchiveReader;
use jiff::Timestamp;

use super::{TranscriptOptions, record};

fn chosen_lines(options: &TranscriptOptions, archive: &SqliteArchive) -> io::Result<Vec<Line>> {
    let final_meeting = options.meeting.filter(|_| options.final_transcript);
    Ok(match final_meeting {
        Some(meeting) => archive.final_lines(meeting)?,
        None => archive.lines(&options.query(Timestamp::now())?)?,
    })
}

pub(crate) fn run(options: &TranscriptOptions) -> io::Result<ExitCode> {
    let path = default_path();
    if !path.exists() {
        return Ok(ExitCode::SUCCESS);
    }
    let lines = chosen_lines(options, &SqliteArchive::open(&path)?)?;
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
