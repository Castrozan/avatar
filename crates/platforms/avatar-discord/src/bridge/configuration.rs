use std::io;
use std::path::{Path, PathBuf};

use crate::presence::Snowflake;

pub struct BridgeConfiguration {
    pub token: String,
    pub listener: Snowflake,
    pub socket: PathBuf,
}

impl BridgeConfiguration {
    pub fn new(token_file: &Path, listener_user_id: &str, socket: PathBuf) -> io::Result<Self> {
        let token = std::fs::read_to_string(token_file)?.trim().to_owned();
        Ok(Self {
            token,
            listener: listener(listener_user_id)?,
            socket,
        })
    }
}

fn listener(text: &str) -> io::Result<Snowflake> {
    text.trim().parse().map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "discord.listener_user_id is not a Discord user id",
        )
    })
}
