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

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::path::PathBuf;

    use super::search_path_lacking;

    fn tools() -> Vec<PathBuf> {
        vec![
            PathBuf::from("/store/tools/bin"),
            PathBuf::from("/profile/bin"),
        ]
    }

    #[test]
    fn the_configured_programs_lead_a_path_that_lacks_them() {
        let chosen = search_path_lacking(&tools(), Some(OsString::from("/usr/bin")));
        assert_eq!(
            chosen,
            Some(OsString::from("/store/tools/bin:/profile/bin:/usr/bin"))
        );
    }

    #[test]
    fn a_path_already_led_by_them_is_kept() {
        let current = Some(OsString::from("/store/tools/bin:/profile/bin:/usr/bin"));
        assert_eq!(search_path_lacking(&tools(), current), None);
    }

    #[test]
    fn a_longer_directory_with_the_same_prefix_does_not_count() {
        let current = Some(OsString::from("/store/tools/bin:/profile/bin-other"));
        assert!(search_path_lacking(&tools(), current).is_some());
    }

    #[test]
    fn nothing_configured_changes_nothing_and_an_empty_path_gets_only_them() {
        assert_eq!(
            search_path_lacking(&[], Some(OsString::from("/usr/bin"))),
            None
        );
        let alone = search_path_lacking(&tools(), None);
        assert_eq!(alone, Some(OsString::from("/store/tools/bin:/profile/bin")));
    }
}
