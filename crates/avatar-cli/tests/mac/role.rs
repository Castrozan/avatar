use std::error::Error;
use std::path::Path;
use std::process::Output;

use super::commands::{TestResult, avatar, text};

const HOSTED_MAC: &str = r#"{"machine": {"role": "remote", "host": "chise", "browser_application": "/Applications/Chromium.app"}}"#;
const UNHOSTED_MAC: &str = r#"{"machine":{"role":"remote"}}"#;

fn on_a_mac(home: &Path, configuration: &str) -> Result<(), Box<dyn Error>> {
    let directory = home.join(".config/avatar");
    std::fs::create_dir_all(&directory)?;
    std::fs::write(directory.join("config.json"), configuration)?;
    Ok(())
}

fn configured(arguments: &[&str], home: &Path) -> Result<Output, Box<dyn Error>> {
    on_a_mac(home, HOSTED_MAC)?;
    Ok(avatar(arguments).env("HOME", home).output()?)
}

#[test]
fn a_flag_the_mac_meeting_does_not_take_is_a_usage_error() -> TestResult {
    let home = tempfile::tempdir()?;
    let output = configured(&["start", "--virtual-only"], home.path())?;
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        text(&output.stderr).trim(),
        "Usage: avatar start|stop|controls"
    );
    Ok(())
}

#[test]
fn a_meeting_without_the_configuration_names_the_missing_setting() -> TestResult {
    let home = tempfile::tempdir()?;
    on_a_mac(home.path(), UNHOSTED_MAC)?;
    let output = avatar(&["start"]).env("HOME", home.path()).output()?;
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("machine.host is not set"));
    Ok(())
}

#[test]
fn listening_options_follow_argparse_exit_codes() -> TestResult {
    let home = tempfile::tempdir()?;
    on_a_mac(home.path(), UNHOSTED_MAC)?;
    let exit_code = |arguments: &[&str]| {
        let output = avatar(arguments).env("HOME", home.path()).output();
        output.map(|finished| finished.status.code())
    };
    assert_eq!(exit_code(&["listen", "start", "--bogus"])?, Some(2));
    assert_eq!(exit_code(&["listen", "start", "-h"])?, Some(0));
    assert_eq!(exit_code(&["listen", "start", "--language"])?, Some(2));
    Ok(())
}
