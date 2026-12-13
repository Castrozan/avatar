use std::io;
use std::path::PathBuf;

use crate::presence::Snowflake;

pub const TOKEN_FILE_VARIABLE: &str = "AVATAR_DISCORD_BOT_TOKEN_FILE";
pub const LISTENER_VARIABLE: &str = "AVATAR_DISCORD_LISTENER_USER_ID";

pub struct BridgeConfiguration {
    pub token: String,
    pub listener: Snowflake,
    pub socket: PathBuf,
}

impl BridgeConfiguration {
    pub fn from_environment(socket: PathBuf) -> io::Result<Self> {
        let token_file = variable(TOKEN_FILE_VARIABLE)?;
        let token = std::fs::read_to_string(token_file)?.trim().to_owned();
        let listener = listener(&variable(LISTENER_VARIABLE)?)?;
        Ok(Self {
            token,
            listener,
            socket,
        })
    }
}

fn variable(name: &str) -> io::Result<String> {
    std::env::var(name).map_err(|_| invalid(format!("{name} is not set")))
}

fn listener(text: &str) -> io::Result<Snowflake> {
    text.trim()
        .parse()
        .map_err(|_| invalid(format!("{LISTENER_VARIABLE} is not a Discord user id")))
}

fn invalid(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}
