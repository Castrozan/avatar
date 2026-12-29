use std::collections::HashSet;
use std::io;
use std::path::PathBuf;

use crate::presence::Snowflake;

pub struct BotConfiguration {
    pub name: String,
    pub token_file: PathBuf,
}

pub struct BridgeConfiguration {
    pub bots: Vec<BotConfiguration>,
    pub default_bot: String,
    pub listener: Snowflake,
    pub socket: PathBuf,
}

impl BridgeConfiguration {
    pub fn new(
        bots: Vec<BotConfiguration>,
        default_bot: &str,
        listener_user_id: &str,
        socket: PathBuf,
    ) -> io::Result<Self> {
        let names: HashSet<_> = bots.iter().map(|bot| bot.name.as_str()).collect();
        if names.len() != bots.len() {
            return Err(invalid("discord.bots names must be unique"));
        }
        if !names.contains(default_bot) {
            return Err(invalid("discord.default_bot is not one of discord.bots"));
        }
        Ok(Self {
            default_bot: default_bot.to_owned(),
            listener: listener(listener_user_id)?,
            bots,
            socket,
        })
    }
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

fn listener(text: &str) -> io::Result<Snowflake> {
    text.trim()
        .parse()
        .map_err(|_| invalid("discord.listener_user_id is not a Discord user id"))
}
