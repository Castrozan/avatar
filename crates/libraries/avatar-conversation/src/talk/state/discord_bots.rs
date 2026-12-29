use avatar_listening::listener::session::{DISCORD_BOTS_FILE, DiscordBots};

use super::this_pane;
use crate::talk::failure::TalkFailure;
use crate::talk::ports::{Environment, Files};

fn read(files: &mut impl Files) -> DiscordBots {
    let text = files.read(DISCORD_BOTS_FILE);
    text.and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn write(files: &mut impl Files, bots: &DiscordBots) -> Result<(), TalkFailure> {
    let text = serde_json::to_string(bots).map_err(|error| TalkFailure::new(error.to_string()))?;
    files.write(DISCORD_BOTS_FILE, &text);
    Ok(())
}

pub fn register(
    boundary: &mut (impl Files + Environment),
    bot: Option<&str>,
) -> Result<(), TalkFailure> {
    let mut bots = read(boundary);
    let pane = this_pane(boundary).unwrap_or_default();
    bots.insert(pane, bot.map(str::to_owned));
    write(boundary, &bots)
}

pub fn unregister(
    boundary: &mut (impl Files + Environment),
) -> Result<Option<Option<String>>, TalkFailure> {
    let mut bots = read(boundary);
    let pane = this_pane(boundary).unwrap_or_default();
    let removed = bots.remove(&pane);
    write(boundary, &bots)?;
    Ok(removed)
}

pub fn forget_all(files: &mut impl Files) -> Result<(), TalkFailure> {
    write(files, &DiscordBots::new())
}

#[must_use]
pub fn bot_of_this_pane(boundary: &mut (impl Files + Environment)) -> Option<String> {
    let pane = this_pane(boundary).unwrap_or_default();
    read(boundary).remove(&pane).flatten()
}

#[must_use]
pub fn registered(files: &mut impl Files) -> Vec<Option<String>> {
    let mut bots: Vec<_> = read(files).into_values().collect();
    bots.sort();
    bots.dedup();
    bots
}
