use std::fs;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::name::{source_of, start_of};

pub const SAMPLES_PER_SECOND: u32 = 16_000;
const BYTES_PER_SAMPLE: u32 = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct Recording {
    pub path: PathBuf,
    pub source: String,
    pub started_at: f64,
    pub ended_at: f64,
}

fn seconds_of(bytes: u64) -> f64 {
    let bytes_per_second = u64::from(SAMPLES_PER_SECOND * BYTES_PER_SAMPLE);
    let milliseconds = bytes.saturating_mul(1000) / bytes_per_second;
    Duration::from_millis(milliseconds).as_secs_f64()
}

fn recording_at(path: &Path) -> io::Result<Option<Recording>> {
    let (Some(started_at), Some(source)) = (start_of(path), source_of(path)) else {
        return Ok(None);
    };
    Ok(Some(Recording {
        path: path.to_owned(),
        source: source.to_owned(),
        started_at,
        ended_at: started_at + seconds_of(fs::metadata(path)?.len()),
    }))
}

pub fn recordings_between(directory: &Path, since: f64, until: f64) -> io::Result<Vec<Recording>> {
    if !directory.exists() {
        return Ok(Vec::new());
    }
    let mut found = Vec::new();
    for entry in fs::read_dir(directory)? {
        found.extend(recording_at(&entry?.path())?);
    }
    found.retain(|recording| recording.started_at <= until && recording.ended_at >= since);
    found.sort_by(|left, right| left.started_at.total_cmp(&right.started_at));
    Ok(found)
}

fn byte_at(seconds: f64) -> u64 {
    let since_start = Duration::try_from_secs_f64(seconds).unwrap_or_default();
    let samples = since_start.as_millis() * u128::from(SAMPLES_PER_SECOND) / 1000;
    u64::try_from(samples * u128::from(BYTES_PER_SAMPLE)).unwrap_or(u64::MAX)
}

impl Recording {
    pub fn sound_between(&self, since: f64, until: f64) -> io::Result<Vec<u8>> {
        let first = byte_at(since - self.started_at);
        let length = byte_at(until - self.started_at).saturating_sub(first);
        let mut sound = Vec::new();
        let mut file = fs::File::open(&self.path)?;
        file.seek(SeekFrom::Start(first))?;
        file.take(length).read_to_end(&mut sound)?;
        Ok(sound)
    }
}
