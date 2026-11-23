use avatar_floor::agent_pane::{HERDR_PANE_VARIABLE, as_the_caller};

pub const PANE_VARIABLE: &str = HERDR_PANE_VARIABLE;
pub const CALLER_HOLDS_INPUT_VARIABLE: &str = "AVATAR_CALLER_HOLDS_INPUT";
const TALK_COMMAND: &str = "avatar";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForwardedCommand {
    pub room: String,
    pub command: Vec<String>,
}

#[must_use]
pub fn this_host(configured_host: Option<&str>, hostname: &str) -> String {
    configured_host
        .filter(|host| !host.is_empty())
        .unwrap_or_else(|| {
            hostname
                .split_once('.')
                .map_or(hostname, |(short, _)| short)
        })
        .to_owned()
}

#[must_use]
pub fn command_in_the_room(
    arguments: &[String],
    pane: Option<&str>,
    this_host: &str,
) -> Vec<String> {
    let mut command = as_the_caller(pane, Some(this_host));
    command.push(TALK_COMMAND.to_owned());
    command.extend(arguments.iter().cloned());
    command
}

#[must_use]
pub fn forwarding_plan(
    room: Option<&str>,
    this_host: &str,
    arguments: &[String],
    pane: Option<&str>,
) -> Option<ForwardedCommand> {
    let room = room.filter(|value| !value.is_empty() && *value != this_host)?;
    Some(ForwardedCommand {
        room: room.to_owned(),
        command: command_in_the_room(arguments, pane, this_host),
    })
}
