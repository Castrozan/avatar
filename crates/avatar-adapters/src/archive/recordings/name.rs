use std::path::Path;
use std::time::Duration;

const EXTENSION: &str = "pcm";

pub(super) fn name_of(source: &str, started_at: f64) -> String {
    let started = Duration::try_from_secs_f64(started_at).unwrap_or_default();
    format!("{}-{source}.{EXTENSION}", started.as_millis())
}

fn parts_of(path: &Path) -> Option<(u64, &str)> {
    let named = path.extension().is_some_and(|found| found == EXTENSION);
    let (started, source) = path.file_stem()?.to_str()?.split_once('-')?;
    named.then_some((started.parse().ok()?, source))
}

pub(super) fn start_of(path: &Path) -> Option<f64> {
    parts_of(path).map(|(started, _)| Duration::from_millis(started).as_secs_f64())
}

pub(super) fn source_of(path: &Path) -> Option<&str> {
    parts_of(path).map(|(_, source)| source)
}
