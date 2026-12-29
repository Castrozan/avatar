use std::collections::BTreeMap;
use std::path::Path;

use super::records::DISCORD_BOTS_FILE;

pub type DiscordBots = BTreeMap<String, Option<String>>;

#[must_use]
pub fn bots_of_directory(directory: &Path) -> DiscordBots {
    let text = std::fs::read_to_string(directory.join(DISCORD_BOTS_FILE));
    text.ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}
