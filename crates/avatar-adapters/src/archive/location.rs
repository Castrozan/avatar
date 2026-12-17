use std::path::PathBuf;

#[must_use]
pub fn state_directory() -> PathBuf {
    let state_home = std::env::var_os("XDG_STATE_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from);
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let base = state_home.unwrap_or_else(|| home.join(".local").join("state"));
    base.join("avatar")
}

#[must_use]
pub fn default_path() -> PathBuf {
    state_directory().join("transcript.sqlite")
}
