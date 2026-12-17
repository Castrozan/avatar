use std::ffi::OsString;
use std::path::{Path, PathBuf};

use proptest::prelude::*;

use super::{default_directory, resolved_directory};

fn directories() -> impl Strategy<Value = PathBuf> {
    "/[a-z]{1,8}(/[a-z]{1,8}){0,2}".prop_map(PathBuf::from)
}

proptest! {
    #[test]
    fn the_environment_wins_over_the_configuration_and_the_default(
        environment in directories(),
        configured in proptest::option::of(directories()),
        default in directories(),
    ) {
        let resolved = resolved_directory(
            Some(OsString::from(&environment)),
            configured.as_deref(),
            default,
        );
        prop_assert_eq!(resolved, environment);
    }

    #[test]
    fn the_configuration_wins_over_the_default_when_the_environment_is_unset(
        configured in directories(),
        default in directories(),
    ) {
        let resolved = resolved_directory(None, Some(&configured), default);
        prop_assert_eq!(resolved, configured);
    }

    #[test]
    fn the_default_is_used_when_nothing_else_is_set(default in directories()) {
        prop_assert_eq!(resolved_directory(None, None, default.clone()), default);
    }

    #[test]
    fn the_default_sits_under_the_home_of_the_system(home in directories(), on_macos: bool) {
        let directory = default_directory(Some(OsString::from(&home)), on_macos);
        prop_assert!(directory.starts_with(&home));
        prop_assert_ne!(directory, home);
    }
}

#[test]
fn the_defaults_name_the_google_chrome_directory_of_each_system() {
    let home = Some(OsString::from("/home/user"));
    assert_eq!(
        default_directory(home.clone(), false),
        Path::new("/home/user/.config/google-chrome")
    );
    assert_eq!(
        default_directory(home, true),
        Path::new("/home/user/Library/Application Support/Google/Chrome")
    );
}
