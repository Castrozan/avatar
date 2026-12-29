use serde_json::Value;

use crate::talk::failure::TalkFailure;
use crate::talk::ports::exec::run_unchecked;
use crate::talk::ports::{Clock, Files, Subprocess};
use crate::talk::state::discord_bots::{forget_all, registered};

const DISCORD_VOICE: &str = "discord-voice";
const COMMAND_TIMEOUT_SECONDS: f64 = 30.0;
const JOIN_TIMEOUT_SECONDS: f64 = 75.0;
const STATUS_TIMEOUT_SECONDS: f64 = 5.0;
const JOIN_WAIT_SECONDS: f64 = 20.0;
const POLL_SECONDS: f64 = 0.5;
const COULD_NOT_JOIN: &str = "The avatar could not join a Discord call";
const JOIN_REFUSALS: [(&str, &str); 6] = [
    (
        "listener_not_in_a_voice_channel",
        "join a Discord voice channel first",
    ),
    (
        "voice_connection_failed",
        "the Discord bot could not connect to your voice channel",
    ),
    (
        "bridge_did_not_start",
        "the Discord bridge did not start, see the avatar-discord-voice unit",
    ),
    (
        "bridge_closed_the_connection",
        "the Discord bridge stopped while joining",
    ),
    ("unknown_bot", "no such bot is configured for the Discord bridge"),
    (
        "gateway_refused",
        "Discord refused the bot's session, see the avatar-discord-voice unit",
    ),
];

fn run_discord_voice(
    process: &mut impl Subprocess,
    subcommand: &str,
    bot: Option<&str>,
    timeout_seconds: f64,
) -> String {
    let mut argv = vec!["avatar", DISCORD_VOICE, subcommand];
    argv.extend(bot.map(|bot| ["--bot", bot]).into_iter().flatten());
    run_unchecked(process, &argv, Some(timeout_seconds))
        .map_or_else(|_| String::new(), |output| output.stdout)
}

fn read_bots(process: &mut impl Subprocess, bot: Option<&str>) -> Option<Vec<Value>> {
    let stdout = run_discord_voice(process, "status", bot, STATUS_TIMEOUT_SECONDS);
    let status: Value = serde_json::from_str(&stdout).ok()?;
    status.get("bots")?.as_array().cloned()
}

fn read_status(process: &mut impl Subprocess, bot: Option<&str>) -> Option<Value> {
    let bots = read_bots(process, bot)?;
    let wanted = |entry: &&Value| match bot {
        Some(name) => entry["name"] == name,
        None => entry["default"] == Value::Bool(true),
    };
    bots.iter().find(wanted).cloned()
}

fn refusal_text(error: &Value) -> String {
    let name = error
        .as_str()
        .map_or_else(|| error.to_string(), str::to_owned);
    let known = JOIN_REFUSALS.iter().find(|(code, _)| *code == name);
    known.map_or_else(
        || format!("the Discord bridge refused with {name}"),
        |(_, text)| (*text).to_owned(),
    )
}

fn join_refusal(reply: Option<&Value>) -> Option<String> {
    let Some(Value::Object(fields)) = reply else {
        return Some("the Discord bridge did not answer".to_owned());
    };
    fields
        .get("error")
        .filter(|error| !error.is_null())
        .map(refusal_text)
}

pub fn in_call(process: &mut impl Subprocess, bot: Option<&str>) -> bool {
    read_status(process, bot).is_some_and(|status| status["joined"] == Value::Bool(true))
}

pub fn listener_left_the_call(process: &mut impl Subprocess) -> bool {
    read_bots(process, None).is_some_and(|bots| !bots.iter().any(with_the_listener))
}

fn with_the_listener(status: &Value) -> bool {
    status["joined"] == Value::Bool(true) && status["listener_present"] == Value::Bool(true)
}

pub fn join(
    boundary: &mut (impl Subprocess + Clock),
    bot: Option<&str>,
) -> Result<(), TalkFailure> {
    let stdout = run_discord_voice(boundary, "join", bot, JOIN_TIMEOUT_SECONDS);
    if let Some(refusal) = join_refusal(serde_json::from_str(&stdout).ok().as_ref()) {
        return Err(TalkFailure::new(format!("{COULD_NOT_JOIN}: {refusal}")));
    }
    let deadline = boundary.monotonic() + JOIN_WAIT_SECONDS;
    while !in_call(boundary, bot) {
        wait_or_give_up(boundary, deadline)?;
    }
    Ok(())
}

fn wait_or_give_up(clock: &mut impl Clock, deadline: f64) -> Result<(), TalkFailure> {
    if clock.monotonic() > deadline {
        return Err(TalkFailure::new(format!(
            "{COULD_NOT_JOIN}: the Discord bridge did not join in time"
        )));
    }
    clock.sleep(POLL_SECONDS);
    Ok(())
}

pub fn leave(process: &mut impl Subprocess, bot: Option<&str>) {
    run_discord_voice(process, "leave", bot, COMMAND_TIMEOUT_SECONDS);
}

pub fn leave_all(boundary: &mut (impl Subprocess + Files), also: Option<&str>) {
    let mut bots = registered(boundary);
    let also = also.map(str::to_owned);
    if !bots.contains(&also) {
        bots.push(also);
    }
    drop(forget_all(boundary));
    for bot in &bots {
        leave(boundary, bot.as_deref());
    }
}

pub fn release(boundary: &mut (impl Subprocess + Files), bot: Option<String>) {
    let default = read_status(boundary, None)
        .and_then(|status| status["name"].as_str().map(str::to_owned));
    let named = |bot: &Option<String>| bot.clone().or_else(|| default.clone());
    let leaving = named(&bot);
    let still_used = registered(boundary)
        .iter()
        .any(|other| named(other) == leaving);
    if !still_used {
        leave(boundary, leaving.as_deref());
    }
}
