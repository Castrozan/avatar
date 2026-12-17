use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlPorts {
    pub websocket: u16,
    pub http: u16,
    pub renderer: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlEnvironment {
    pub websocket_port: u16,
    pub http_port: u16,
    pub renderer_port: String,
    pub audio_monitor: Option<String>,
    pub audio_directory: PathBuf,
}

impl ControlEnvironment {
    #[must_use]
    pub fn new(ports: ControlPorts, audio_monitor: Option<String>, home: &Path) -> Self {
        Self {
            websocket_port: ports.websocket,
            http_port: ports.http,
            renderer_port: ports.renderer.to_string(),
            audio_monitor: audio_monitor.filter(|name| !name.is_empty()),
            audio_directory: home.join(".cache").join("clever-avatar").join("tts"),
        }
    }
}
