use crate::fakes::executable;
use avatar_listening::conversation_state::ListenerPurpose;
use avatar_mac::edge::room::{MacRoom, MacRoomSettings};
use avatar_mac::session::ListeningPlan;
use avatar_seat::local::SeatConfig;
use avatar_seat::meetings::camera::CameraConfig;
use std::path::Path;

pub(crate) fn launchctl(directory: &Path) -> std::io::Result<std::path::PathBuf> {
    let running = directory.join("running");
    let body = format!(
        "printf '%s\\n' \"$*\" >> {log}\ncase \"$1\" in\nprint) [ -f {running} ] && printf '\\tstate = running\\n' ;;\nkickstart) touch {running} ;;\nkill) rm -f {running} ;;\nesac",
        log = directory.join("log").display(),
        running = running.display(),
    );
    executable(directory, "launchctl", &body)
}

pub(crate) fn audio_switcher(directory: &Path) -> std::io::Result<std::path::PathBuf> {
    let body = format!(
        "printf '%s\\n' \"$*\" >> {log}\ncase \"$1\" in\n-c) printf '{{\"name\": \"Headset\", \"type\": \"%s\", \"id\": \"7\", \"uid\": \"%s\"}}\\n' \"$3\" \"$(cat {directory}/default-$3 2>/dev/null || printf headset-$3)\" ;;\n-t) case \"$4\" in gone*) exit 1 ;; esac; printf '%s' \"$4\" > {directory}/default-$2 ;;\nesac",
        log = directory.join("switches").display(),
        directory = directory.display(),
    );
    executable(directory, "SwitchAudioSource", &body)
}

pub(crate) fn volume_setter(directory: &Path) -> std::io::Result<std::path::PathBuf> {
    let body = format!(
        "cat {directory}/default-output > {directory}/opened-device\n(cat {directory}/default-system 2>/dev/null || printf headset-system) > {directory}/opened-system-device\nprintf '%s' \"$2\" > {directory}/volume",
        directory = directory.display()
    );
    executable(directory, "osascript", &body)
}

pub(crate) fn config_of(directory: &Path) -> SeatConfig {
    SeatConfig {
        avatar_host: "chise".to_owned(),
        browser_application: "/Applications/Chromium.app".to_owned(),
        home: directory.display().to_string(),
        holder_program: String::new(),
        machine_name: None,
    }
}

pub(crate) fn camera_of(config: &SeatConfig) -> CameraConfig {
    CameraConfig {
        home: config.home.clone(),
        application: "/Applications/OBS.app".to_owned(),
        start_script: "start.lua".to_owned(),
    }
}

pub(crate) fn settings_of(directory: &Path) -> std::io::Result<MacRoomSettings> {
    Ok(MacRoomSettings {
        camera: camera_of(&config_of(directory)),
        config: config_of(directory),
        session_directory: directory.join("session"),
        user_identifier: 501,
        avatar: "avatar".into(),
        launchctl: launchctl(directory)?,
        audio_switcher: audio_switcher(directory)?,
        volume_setter: volume_setter(directory)?,
    })
}

pub(crate) fn room(directory: &Path) -> TestResult2<MacRoom> {
    Ok(MacRoom::on_this_mac(settings_of(directory)?)?)
}

pub(crate) type TestResult2<Value> = Result<Value, Box<dyn std::error::Error>>;

pub(super) fn meeting_plan() -> ListeningPlan {
    ListeningPlan {
        purpose: ListenerPurpose::Meeting,
        sources: vec![("meeting".to_owned(), "meeting".to_owned())],
        language: Some("pt".to_owned()),
        identify_speakers: true,
        barge_in: false,
        local_only: false,
    }
}
