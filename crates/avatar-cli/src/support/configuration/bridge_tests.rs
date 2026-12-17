use std::error::Error;
use std::path::PathBuf;

use tempfile::{TempDir, tempdir};

use super::Configuration;

type TestResult = Result<(), Box<dyn Error>>;

fn token_in(directory: &TempDir) -> std::io::Result<PathBuf> {
    let token_file = directory.path().join("token");
    std::fs::write(&token_file, "secret\n")?;
    Ok(token_file)
}

#[test]
fn the_bridge_reads_the_token_file_the_discord_section_names() -> TestResult {
    let directory = tempdir()?;
    let token_file = token_in(&directory)?;
    let text = format!(
        r#"{{"discord": {{"bot_token_file": "{}", "listener_user_id": "42"}}}}"#,
        token_file.display()
    );
    let bridge = Configuration::parse(&text)?.bridge_configuration(PathBuf::from("/s"))?;
    assert_eq!(bridge.token, "secret");
    assert_eq!(bridge.socket, PathBuf::from("/s"));
    Ok(())
}

#[test]
fn the_bridge_refuses_to_start_without_a_discord_section() {
    let failure = Configuration::default().bridge_configuration(PathBuf::from("/s"));
    let message = failure.err().map(|error| error.to_string());
    assert_eq!(
        message.as_deref(),
        Some("the discord section of the configuration is missing")
    );
}
