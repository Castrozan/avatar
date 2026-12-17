use std::error::Error;
use std::ffi::OsString;
use std::path::Path;

use super::{Configuration, configuration_file};

type TestResult = Result<(), Box<dyn Error>>;

#[test]
fn a_machine_without_a_file_runs_with_the_defaults() -> TestResult {
    let directory = tempfile::tempdir()?;
    let configuration = Configuration::load_from(&directory.path().join("absent.json"))?;
    assert_eq!(configuration, Configuration::default());
    Ok(())
}

fn refusal_of(file: &Path) -> Result<String, Box<dyn Error>> {
    let refusal = Configuration::load_from(file).err();
    Ok(refusal.ok_or("a misspelled key was accepted")?.to_string())
}

#[test]
fn a_misspelled_key_is_refused_with_the_file_named() -> TestResult {
    let directory = tempfile::tempdir()?;
    let file = directory.path().join("config.json");
    std::fs::write(&file, r#"{"machine": {"rol": "host"}}"#)?;
    let message = refusal_of(&file)?;
    assert!(
        message.starts_with(&file.display().to_string()),
        "{message}"
    );
    Ok(())
}

#[test]
fn the_file_lives_under_the_configuration_home_or_else_under_home() {
    let home = Some(OsString::from("/home/user"));
    let chosen = configuration_file(Some(OsString::from("/xdg")), home.clone());
    assert_eq!(chosen, Path::new("/xdg/avatar/config.json"));
    let relative = configuration_file(Some(OsString::from("relative")), home.clone());
    assert_eq!(relative, Path::new("/home/user/.config/avatar/config.json"));
    assert_eq!(configuration_file(None, home), relative);
}
