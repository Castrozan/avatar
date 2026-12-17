use std::ffi::OsString;
use std::path::{Path, PathBuf};

const BROWSER_DIRECTORY_VARIABLE: &str = "AVATAR_MEETING_BROWSER_DIRECTORY";
const MACOS_DIRECTORY: &str = "Library/Application Support/Google/Chrome";
const LINUX_DIRECTORY: &str = ".config/google-chrome";

pub(in crate::start::meeting) fn browser_directory(configured: Option<&Path>) -> PathBuf {
    let default = default_directory(std::env::var_os("HOME"), cfg!(target_os = "macos"));
    resolved_directory(
        std::env::var_os(BROWSER_DIRECTORY_VARIABLE),
        configured,
        default,
    )
}

fn resolved_directory(
    from_environment: Option<OsString>,
    configured: Option<&Path>,
    default: PathBuf,
) -> PathBuf {
    from_environment
        .map(PathBuf::from)
        .or_else(|| configured.map(Path::to_path_buf))
        .unwrap_or(default)
}

fn default_directory(home: Option<OsString>, on_macos: bool) -> PathBuf {
    let home = home.map(PathBuf::from).unwrap_or_default();
    home.join(if on_macos {
        MACOS_DIRECTORY
    } else {
        LINUX_DIRECTORY
    })
}

#[cfg(test)]
mod tests;
