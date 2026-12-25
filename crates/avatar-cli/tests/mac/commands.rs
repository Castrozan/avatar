use std::error::Error;
use std::process::Command;

pub(super) type TestResult = Result<(), Box<dyn Error>>;

pub(super) fn avatar(arguments: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_avatar"));
    command.args(arguments).env_clear();
    command
}

pub(super) fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

const COMMAND_NAMES: [&str; 6] = [
    "seat",
    "microphone",
    "play",
    "call-capture",
    "seat-holder",
    "install-call-audio-drivers",
];

const COMMANDS_OF_THE_ROLE: [&str; 4] = ["start", "stop", "listen", "wake"];

fn listed_commands(help: &str) -> Vec<&str> {
    let commands = help.split("Commands:").nth(1).unwrap_or_default();
    let before_options = commands.split("Options:").next().unwrap_or_default();
    let first_words = before_options
        .lines()
        .map(|line| line.split_whitespace().next());
    first_words.flatten().collect()
}

#[test]
fn the_mac_commands_are_listed() -> TestResult {
    let output = avatar(&["mac", "--help"]).output()?;
    let help = text(&output.stdout);
    let listed = listed_commands(&help);
    for name in COMMAND_NAMES {
        assert!(listed.contains(&name), "{name} is missing from {help}");
    }
    Ok(())
}

#[test]
fn the_mac_lists_no_command_the_role_already_runs() -> TestResult {
    let output = avatar(&["mac", "--help"]).output()?;
    let help = text(&output.stdout);
    let listed = listed_commands(&help);
    for name in COMMANDS_OF_THE_ROLE.into_iter().chain(["meeting", "talk"]) {
        assert!(!listed.contains(&name), "{name} is listed in {help}");
    }
    Ok(())
}

#[test]
fn installing_no_drivers_changes_nothing() -> TestResult {
    let output = avatar(&["mac", "install-call-audio-drivers"]).output()?;
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty());
    Ok(())
}

#[test]
fn playing_a_missing_recording_fails_without_crashing() -> TestResult {
    let output = avatar(&["mac", "play", "/nonexistent/recording.wav"]).output()?;
    assert_eq!(output.status.code(), Some(1), "{}", text(&output.stderr));
    Ok(())
}
