use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::listener::session::ROOM_HEARING_FILE;

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RoomHearing {
    pub voices: Option<Vec<String>>,
    pub strictness: Option<f64>,
    pub quietest_decibels: Option<f64>,
}

impl RoomHearing {
    pub fn chosen(directory: &Path) -> io::Result<Self> {
        match fs::read_to_string(directory.join(ROOM_HEARING_FILE)) {
            Ok(text) => Ok(serde_json::from_str(&text)?),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }

    pub fn choose(&self, directory: &Path) -> io::Result<()> {
        let staged = directory.join(".room-hearing.json");
        fs::write(&staged, serde_json::to_vec(self)?)?;
        fs::rename(staged, directory.join(ROOM_HEARING_FILE))
    }

    pub fn follow_the_configuration(directory: &Path) -> io::Result<()> {
        match fs::remove_file(directory.join(ROOM_HEARING_FILE)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }
}
