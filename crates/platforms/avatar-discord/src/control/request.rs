use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::presence::Snowflake;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bot: Option<String>,
    #[serde(flatten)]
    pub command: Command,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case")]
pub enum Command {
    Status,
    Join {
        #[serde(default)]
        channel: Option<Snowflake>,
    },
    Leave,
    Play {
        path: PathBuf,
    },
    Capture {
        #[serde(default)]
        bots: bool,
        #[serde(default)]
        separate: bool,
    },
    Stream {
        rate: u32,
    },
    Hear {
        #[serde(default)]
        bots: bool,
    },
}

impl Request {
    #[must_use]
    pub fn to(bot: Option<&str>, command: Command) -> Self {
        Self {
            bot: bot.map(str::to_owned),
            command,
        }
    }
}
