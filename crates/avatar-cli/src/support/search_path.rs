use std::ffi::OsString;
use std::io;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

pub(crate) fn search_path_lacking(
    configured: &[PathBuf],
    current: Option<OsString>,
) -> Option<OsString> {
    let leading = std::env::join_paths(configured).ok()?;
    let current = current.unwrap_or_default();
    if leading.is_empty() || already_leads(&current, &leading) {
        return None;
    }
    Some(followed_by(leading, &current))
}

fn followed_by(mut leading: OsString, current: &OsString) -> OsString {
    if !current.is_empty() {
        leading.push(":");
        leading.push(current);
    }
    leading
}

fn already_leads(current: &OsString, leading: &OsString) -> bool {
    let (current, leading) = (current.as_encoded_bytes(), leading.as_encoded_bytes());
    current.starts_with(leading) && matches!(current.get(leading.len()), None | Some(b':'))
}

pub(crate) fn reenter_with(search_path: OsString) -> io::Error {
    let program = match std::env::current_exe() {
        Ok(program) => program,
        Err(error) => return error,
    };
    Command::new(program)
        .args(std::env::args_os().skip(1))
        .env("PATH", search_path)
        .exec()
}
