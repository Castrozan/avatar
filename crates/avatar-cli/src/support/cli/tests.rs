use std::error::Error;

use avatar_conversation::talk::cli::arguments::TalkArguments;
use clap::{CommandFactory, Parser};

use super::{Cli, Command};

type TestResult = Result<(), Box<dyn Error>>;

const ROLE_COMMANDS: [&str; 7] = [
    "start", "stop", "controls", "listen", "meeting", "wake", "doctor",
];

fn names_of(command: &clap::Command) -> Vec<String> {
    command
        .get_subcommands()
        .map(|subcommand| subcommand.get_name().to_owned())
        .collect()
}

#[test]
fn no_conversation_command_is_shadowed_by_a_built_in_command() {
    let built_in = names_of(&Cli::command());
    let shadowed: Vec<String> = names_of(&TalkArguments::command())
        .into_iter()
        .filter(|name| built_in.contains(name))
        .collect();
    assert_eq!(shadowed, Vec::<String>::new());
}

#[test]
fn every_role_command_is_one_top_level_command() {
    let built_in = names_of(&Cli::command());
    for name in ROLE_COMMANDS {
        let count = built_in
            .iter()
            .filter(|candidate| *candidate == name)
            .count();
        assert_eq!(count, 1, "{name}");
    }
}

#[test]
fn a_word_no_built_in_command_owns_reaches_the_conversation_with_its_arguments() -> TestResult {
    let parsed = Cli::try_parse_from(["avatar", "open", "--seat", "discord", "-x"])?;
    let Command::Conversation(arguments) = parsed.command else {
        return Err("the word did not reach the conversation".into());
    };
    assert_eq!(arguments, ["open", "--seat", "discord", "-x"]);
    Ok(())
}
