use std::path::Path;

use avatar_control::control::{ControlEnvironment, ControlPorts};

use crate::support::{TestResult, check};

const PORTS: ControlPorts = ControlPorts {
    websocket: 8765,
    http: 8766,
    renderer: 3000,
};

fn environment_with(audio_monitor: Option<&str>) -> ControlEnvironment {
    ControlEnvironment::new(
        PORTS,
        audio_monitor.map(str::to_owned),
        Path::new("/home/test"),
    )
}

#[test]
fn the_configured_ports_reach_the_environment() -> TestResult {
    let found = environment_with(None);
    let ports = (found.websocket_port, found.http_port);
    check(ports == (8765, 8766), "ports")?;
    check(found.renderer_port == "3000", "renderer")
}

#[test]
fn the_audio_directory_lives_under_the_home_cache() -> TestResult {
    let found = environment_with(None);
    let directory = Path::new("/home/test/.cache/clever-avatar/tts");
    check(found.audio_directory == directory, "directory")
}

#[test]
fn audio_monitor_is_taken_only_when_non_empty() -> TestResult {
    let named = environment_with(Some("room.monitor"));
    check(
        named.audio_monitor.as_deref() == Some("room.monitor"),
        "named",
    )?;
    check(environment_with(Some("")).audio_monitor.is_none(), "empty")?;
    check(environment_with(None).audio_monitor.is_none(), "unset")
}
