use std::io;
use std::path::PathBuf;

use avatar_assets::{AssetLocations, ModelLocations, PageLocations, ProcessEnvironment, VoiceLocations};
use avatar_control::camera::VirtualCameraEndpoints;
use avatar_control::command::CommandEndpoints;
use avatar_control::control::ControlPorts;
use avatar_control::synthesis::assembly::SpeechVoiceSettings;
use avatar_discord::bridge::{BotConfiguration, BridgeConfiguration};

use super::Configuration;
use crate::support::elevenlabs_key::elevenlabs_api_key;

const MISSING_DISCORD_SECTION: &str = "the discord section of the configuration is missing";

impl Configuration {
    pub(crate) fn asset_locations(&self) -> AssetLocations {
        AssetLocations {
            data_directory: self.assets.data_directory.clone(),
            ordinary_words: self.assets.ordinary_words.clone(),
            pages: self.page_locations(),
            voices: self.voice_locations(),
            models: self.model_locations(),
        }
    }

    fn page_locations(&self) -> PageLocations {
        PageLocations {
            renderer_root: self.assets.renderer_root.clone(),
            seat_page: self.assets.seat_page.clone(),
            wake_page: self.assets.wake_page.clone(),
        }
    }

    fn voice_locations(&self) -> VoiceLocations {
        VoiceLocations {
            character_voices: self.assets.character_voices.clone(),
            servant_characters: self.assets.servant_characters.clone(),
            voice_directory: self.assets.voice_directory.clone(),
        }
    }

    fn model_locations(&self) -> ModelLocations {
        ModelLocations {
            turn_model: self.assets.turn_model.clone(),
            voice_activity_model: self.assets.voice_activity_model.clone(),
            speaker_model: self.assets.speaker_model.clone(),
        }
    }

    pub(crate) fn speech_voice_settings(&self) -> SpeechVoiceSettings {
        SpeechVoiceSettings {
            assets: self.asset_locations(),
            cloud_api_key: elevenlabs_api_key(&ProcessEnvironment),
            cloud_voice: self.voice.cloud_voice.clone(),
            cloud_language: self.voice.cloud_language.clone(),
            local_voice: self.voice.local_voice.clone(),
        }
    }

    pub(crate) const fn control_ports(&self) -> ControlPorts {
        ControlPorts {
            websocket: self.ports.websocket,
            http: self.ports.http,
            renderer: self.ports.renderer,
        }
    }

    pub(crate) fn websocket_url(&self) -> String {
        format!("ws://127.0.0.1:{}", self.ports.websocket)
    }

    pub(crate) fn command_endpoints(&self) -> CommandEndpoints {
        CommandEndpoints::for_websocket_port(self.ports.websocket)
    }

    pub(crate) fn bridge_configuration(&self, socket: PathBuf) -> io::Result<BridgeConfiguration> {
        let discord = self
            .discord
            .as_ref()
            .ok_or_else(|| io::Error::other(MISSING_DISCORD_SECTION))?;
        let bots = discord.bots.iter().map(|bot| BotConfiguration {
            name: bot.name.clone(),
            token_file: bot.token_file.clone(),
        });
        BridgeConfiguration::new(
            bots.collect(),
            &discord.default_bot,
            &discord.listener_user_id,
            socket,
        )
    }

    pub(crate) fn virtual_camera_endpoints(&self, devtools_port: u16) -> VirtualCameraEndpoints {
        VirtualCameraEndpoints {
            devtools_port,
            renderer_port: self.ports.renderer,
            video_device: self.camera.device.to_string_lossy().into_owned(),
        }
    }
}
