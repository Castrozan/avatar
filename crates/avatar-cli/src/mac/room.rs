use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

use avatar_mac::edge::room::{MacRoom, MacRoomSettings};
use avatar_mac::stage::{
    RENDERER_NOT_READY, RENDERER_PORT, RENDERER_UNIT, set_up, start_and_wait, strike,
};
use avatar_seat::local::SeatConfig;
use avatar_seat::meetings::camera::CameraConfig;
use nix::unistd::getuid;

use super::environment::seat_config;
use crate::support::configuration::Configuration;
use crate::support::runtime::session_directory;

pub(super) const LAUNCHCTL: &str = "/bin/launchctl";
const AVATAR_PROGRAM: &str = "avatar";
const AUDIO_SWITCHER: &str = "SwitchAudioSource";
const VOLUME_SETTER: &str = "/usr/bin/osascript";
const OBS_APPLICATION: &str = "/Applications/OBS.app";
const CAMERA_START_SCRIPT: &str = ".local/share/avatar/start-virtual-camera.lua";

pub(super) fn camera_of(config: &SeatConfig) -> CameraConfig {
    CameraConfig {
        home: config.home.clone(),
        application: OBS_APPLICATION.to_owned(),
        start_script: format!("{}/{CAMERA_START_SCRIPT}", config.home),
    }
}

fn settings_of(config: SeatConfig) -> MacRoomSettings {
    MacRoomSettings {
        camera: camera_of(&config),
        config,
        session_directory: session_directory(),
        user_identifier: getuid().as_raw(),
        avatar: PathBuf::from(AVATAR_PROGRAM),
        launchctl: PathBuf::from(LAUNCHCTL),
        audio_switcher: PathBuf::from(AUDIO_SWITCHER),
        volume_setter: PathBuf::from(VOLUME_SETTER),
    }
}

pub(crate) fn room(configuration: &Configuration) -> io::Result<MacRoom> {
    let settings = settings_of(seat_config(configuration)?);
    MacRoom::on_this_mac(settings).map_err(|failure| io::Error::other(failure.message))
}

pub(super) fn code_of(code: i32) -> ExitCode {
    ExitCode::from(u8::try_from(code).unwrap_or(1))
}

pub(crate) fn start_renderer(configuration: &Configuration) -> io::Result<()> {
    let mut room = room(configuration)?;
    set_up(&mut room).map_err(|failure| io::Error::other(failure.message))?;
    start_and_wait(
        &mut room,
        &[RENDERER_UNIT],
        RENDERER_PORT,
        RENDERER_NOT_READY,
    )
    .map_err(|failure| io::Error::other(failure.message))
}

pub(crate) fn stop_renderer(configuration: &Configuration) -> io::Result<()> {
    strike(&mut room(configuration)?).map_err(|failure| io::Error::other(failure.message))
}
