use std::path::PathBuf;

use avatar_wake::addressing::Language;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Role {
    #[default]
    Linux,
    Mac,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct MachineConfiguration {
    pub(crate) name: Option<String>,
    pub(crate) role: Role,
    pub(crate) peers: Vec<String>,
    pub(crate) browser_application: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct AssetConfiguration {
    pub(crate) data_directory: Option<PathBuf>,
    pub(crate) renderer_root: Option<PathBuf>,
    pub(crate) seat_page: Option<PathBuf>,
    pub(crate) wake_page: Option<PathBuf>,
    pub(crate) character_voices: Option<PathBuf>,
    pub(crate) servant_characters: Option<PathBuf>,
    pub(crate) servant_roster: Option<PathBuf>,
    pub(crate) turn_model: Option<PathBuf>,
    pub(crate) voice_activity_model: Option<PathBuf>,
    pub(crate) speaker_model: Option<PathBuf>,
    pub(crate) voice_directory: Option<PathBuf>,
    pub(crate) ordinary_words: Vec<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct VoiceConfiguration {
    pub(crate) cloud_voice: String,
    pub(crate) cloud_language: String,
    pub(crate) local_voice: String,
    pub(crate) audio_monitor: Option<String>,
    pub(crate) listen_only_to: Vec<String>,
    pub(crate) agent_language: Option<Language>,
}

impl Default for VoiceConfiguration {
    fn default() -> Self {
        Self {
            cloud_voice: String::new(),
            cloud_language: "pt-br".to_owned(),
            local_voice: "pt_BR-faber-medium".to_owned(),
            audio_monitor: None,
            listen_only_to: Vec::new(),
            agent_language: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct PortConfiguration {
    pub(crate) websocket: u16,
    pub(crate) http: u16,
    pub(crate) renderer: u16,
}

impl Default for PortConfiguration {
    fn default() -> Self {
        Self {
            websocket: 8765,
            http: 8766,
            renderer: 3000,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct CameraConfiguration {
    pub(crate) device: PathBuf,
}

impl Default for CameraConfiguration {
    fn default() -> Self {
        Self {
            device: PathBuf::from("/dev/video10"),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct MeetingConfiguration {
    pub(crate) browser_directory: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DiscordConfiguration {
    pub(crate) bots: Vec<DiscordBot>,
    pub(crate) default_bot: String,
    pub(crate) listener_user_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DiscordBot {
    pub(crate) name: String,
    pub(crate) token_file: PathBuf,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct ProgramConfiguration {
    pub(crate) focus_provider: avatar_adapters::commands::FocusProvider,
    pub(crate) search_path: Vec<PathBuf>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct DecisionConfiguration {
    pub(crate) local_url: Option<String>,
}
