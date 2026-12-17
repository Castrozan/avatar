use std::error::Error;
use std::path::Path;
use std::process::Output;

use super::commands::{TestResult, avatar, text};

fn configured(arguments: &[&str], home: &Path) -> Result<Output, Box<dyn Error>> {
    let mut command = avatar(arguments);
    command
        .env("HOME", home)
        .env("AVATAR_HOST", "chise")
        .env("AVATAR_BROWSER_APPLICATION", "/Applications/Chromium.app");
    Ok(command.output()?)
}

fn on_a_mac(home: &Path) -> Result<(), Box<dyn Error>> {
    let directory = home.join(".config/avatar");
    std::fs::create_dir_all(&directory)?;
    std::fs::write(
        directory.join("config.json"),
        r#"{"machine":{"role":"remote"}}"#,
    )?;
    Ok(())
}

#[test]
fn a_flag_the_mac_meeting_does_not_take_is_a_usage_error() -> TestResult {
    let home = tempfile::tempdir()?;
    on_a_mac(home.path())?;
    let output = configured(&["start", "--virtual-only"], home.path())?;
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        text(&output.stderr).trim(),
        "Usage: avatar-start | avatar-stop | avatar-controls"
    );
    Ok(())
}

#[test]
fn a_meeting_without_the_environment_names_the_missing_variable() -> TestResult {
    let home = tempfile::tempdir()?;
    on_a_mac(home.path())?;
    let output = avatar(&["start"]).env("HOME", home.path()).output()?;
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("AVATAR_HOST is not set"));
    Ok(())
}

#[test]
fn listening_options_follow_argparse_exit_codes() -> TestResult {
    let home = tempfile::tempdir()?;
    on_a_mac(home.path())?;
    let exit_code = |arguments: &[&str]| {
        let output = avatar(arguments).env("HOME", home.path()).output();
        output.map(|finished| finished.status.code())
    };
    assert_eq!(exit_code(&["listen", "start", "--bogus"])?, Some(2));
    assert_eq!(exit_code(&["listen", "start", "-h"])?, Some(0));
    assert_eq!(exit_code(&["listen", "start", "--language"])?, Some(2));
    Ok(())
}
