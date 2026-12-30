use crate::listener::session::DiscordBots;

pub const DISCORD_DEVICE: &str = "discord";
pub const DISCORD_CAPTURE_COMMAND: [&str; 3] = ["avatar", "discord-voice", "capture"];
const PULSE_OPTIONS: [&str; 8] = [
    "--client-name=avatar-listener",
    "--property=node.dont-reconnect=true",
    "--property=node.dont-fallback=true",
    "--raw",
    "--format=s16le",
    "--rate=16000",
    "--channels=1",
    "--latency-msec=10",
];

#[must_use]
pub fn capture_command(device: &str) -> Vec<String> {
    let mut words = vec!["parec".to_owned(), format!("--device={device}")];
    words.extend(PULSE_OPTIONS.map(str::to_owned));
    words
}

const DISCORD_BOT_PREFIX: &str = "discord:";

#[must_use]
pub fn is_discord_device(device: &str) -> bool {
    device == DISCORD_DEVICE || device.starts_with(DISCORD_BOT_PREFIX)
}

#[must_use]
pub fn bot_of_device(device: &str) -> Option<&str> {
    device.strip_prefix(DISCORD_BOT_PREFIX)
}

#[must_use]
pub fn discord_command(device: &str) -> Vec<String> {
    let mut words = DISCORD_CAPTURE_COMMAND.map(str::to_owned).to_vec();
    if let Some(bot) = device.strip_prefix(DISCORD_BOT_PREFIX) {
        words.extend(["--bot".to_owned(), bot.to_owned()]);
    }
    words
}

#[must_use]
pub fn hearing_device(device: &str, registered: &DiscordBots) -> String {
    let Some(heard) = device.strip_prefix(DISCORD_BOT_PREFIX).map(Some).or_else(|| {
        (device == DISCORD_DEVICE).then_some(None)
    }) else {
        return device.to_owned();
    };
    let kept = registered.values().any(|bot| bot.as_deref() == heard);
    match registered.values().next() {
        Some(Some(name)) if !kept => format!("{DISCORD_BOT_PREFIX}{name}"),
        Some(None) if !kept => DISCORD_DEVICE.to_owned(),
        _ => device.to_owned(),
    }
}

pub fn command_by_device(
    machine_command: impl Fn(&str) -> Vec<String>,
) -> impl Fn(&str) -> Vec<String> {
    move |device| match device {
        discord if is_discord_device(discord) => discord_command(discord),
        other => machine_command(other),
    }
}
