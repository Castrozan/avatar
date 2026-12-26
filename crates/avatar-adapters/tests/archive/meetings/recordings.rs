use std::error::Error;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use avatar_adapters::archive::recordings::{KEPT_SECONDS, create_recording, recordings_between};

type Outcome = Result<(), Box<dyn Error>>;

const STARTED: f64 = 1_798_300_000.0;
const STILL_KEPT: f64 = STARTED + 60.0;
const NEWEST: f64 = STARTED + KEPT_SECONDS + 30.0;
const BYTES_IN_ONE_SECOND: usize = 32_000;

#[test]
fn a_recording_is_found_by_the_time_it_covers_and_is_private() -> Outcome {
    let directory = tempfile::tempdir()?;
    create_recording(directory.path(), "meeting", STARTED)?
        .write_all(&vec![0; BYTES_IN_ONE_SECOND])?;
    let found = recordings_between(directory.path(), STARTED + 0.5, STARTED + 9.0)?;
    assert_eq!((found.len(), found[0].source.as_str()), (1, "meeting"));
    assert!((found[0].ended_at - STARTED - 1.0).abs() < 0.001);
    assert!(recordings_between(directory.path(), STARTED + 2.0, STARTED + 9.0)?.is_empty());
    let mode = found[0].path.metadata()?.permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    Ok(())
}

fn record_at(directory: &Path, starts: &[f64]) -> Outcome {
    for started_at in starts {
        create_recording(directory, "human", *started_at)?;
    }
    Ok(())
}

#[test]
fn a_new_recording_removes_only_the_expired_ones() -> Outcome {
    let directory = tempfile::tempdir()?;
    let unrelated = directory.path().join("notes.txt");
    std::fs::write(&unrelated, "kept")?;
    record_at(directory.path(), &[STARTED, STILL_KEPT, NEWEST])?;
    let left = recordings_between(directory.path(), 0.0, f64::MAX)?;
    let starts: Vec<f64> = left.iter().map(|found| found.started_at).collect();
    assert_eq!(starts, [STILL_KEPT, NEWEST]);
    assert!(unrelated.exists());
    Ok(())
}

#[test]
fn a_recording_gives_back_the_sound_of_one_moment() -> Outcome {
    let directory = tempfile::tempdir()?;
    let mut file = create_recording(directory.path(), "meeting", STARTED)?;
    file.write_all(&vec![1; BYTES_IN_ONE_SECOND])?;
    file.write_all(&vec![2; BYTES_IN_ONE_SECOND])?;
    let found = recordings_between(directory.path(), STARTED, STARTED + 2.0)?;
    let second = found[0].sound_between(STARTED + 1.0, STARTED + 9.0)?;
    assert_eq!(second, vec![2; BYTES_IN_ONE_SECOND]);
    Ok(())
}
