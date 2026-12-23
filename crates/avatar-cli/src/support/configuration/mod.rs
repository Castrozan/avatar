mod mapping;
mod pieces;
mod sections;

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use pieces::PieceConfiguration;
use sections::{
    AssetConfiguration, CameraConfiguration, DiscordConfiguration, MachineConfiguration,
    MeetingConfiguration, PortConfiguration, ProgramConfiguration, VoiceConfiguration,
};

pub(crate) use sections::Role;

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Configuration {
    pub(crate) machine: MachineConfiguration,
    pub(crate) assets: AssetConfiguration,
    pub(crate) voice: VoiceConfiguration,
    pub(crate) ports: PortConfiguration,
    pub(crate) camera: CameraConfiguration,
    pub(crate) meeting: MeetingConfiguration,
    pub(crate) discord: Option<DiscordConfiguration>,
    pub(crate) programs: ProgramConfiguration,
    pub(crate) pieces: PieceConfiguration,
}

impl Configuration {
    pub(crate) fn load() -> io::Result<Self> {
        let file = configuration_file(
            std::env::var_os("XDG_CONFIG_HOME"),
            std::env::var_os("HOME"),
        );
        Self::load_from(&file)
    }

    pub(crate) fn load_from(file: &Path) -> io::Result<Self> {
        match std::fs::read_to_string(file) {
            Ok(text) => Self::parse(&text).map_err(|error| malformed(file, &error)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }

    pub(crate) fn parse(text: &str) -> serde_json::Result<Self> {
        serde_json::from_str(text)
    }

    pub(crate) fn render(&self) -> serde_json::Result<String> {
        serde_json::to_string_pretty(self)
    }
}

pub(crate) fn configuration_file(
    configuration_home: Option<OsString>,
    home: Option<OsString>,
) -> PathBuf {
    let base = configuration_home
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home.map(PathBuf::from).unwrap_or_default().join(".config"));
    base.join("avatar").join("config.json")
}

fn malformed(file: &Path, error: &serde_json::Error) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("{}: {error}", file.display()),
    )
}

#[cfg(test)]
mod bridge_tests;
#[cfg(test)]
mod endpoint_tests;
#[cfg(test)]
mod loading_tests;
#[cfg(test)]
mod mapping_tests;
#[cfg(test)]
mod pieces_tests;
#[cfg(test)]
mod tests;
