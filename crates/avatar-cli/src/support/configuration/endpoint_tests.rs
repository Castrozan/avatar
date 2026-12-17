use super::Configuration;
use super::mapping_tests::{CONFIGURED, TestResult};

#[test]
fn the_speech_voice_settings_carry_the_voice_section_and_the_assets() -> TestResult {
    let settings = Configuration::parse(CONFIGURED)?.speech_voice_settings();
    assert_eq!(settings.cloud_voice, "nova");
    assert_eq!(settings.cloud_language, "en-us");
    assert_eq!(settings.local_voice, "en_US-lessac-medium");
    assert_eq!(
        settings.assets.voices.servant_characters,
        Some("/sc".into())
    );
    Ok(())
}

#[test]
fn the_ports_section_feeds_the_control_server() -> TestResult {
    let ports = Configuration::parse(CONFIGURED)?.control_ports();
    assert_eq!(
        (ports.websocket, ports.http, ports.renderer),
        (9001, 9002, 9003)
    );
    Ok(())
}

#[test]
fn the_command_client_connects_to_the_websocket_port() -> TestResult {
    let configuration = Configuration::parse(CONFIGURED)?;
    assert_eq!(configuration.websocket_url(), "ws://127.0.0.1:9001");
    assert_eq!(
        configuration.command_endpoints().control_url,
        "ws://127.0.0.1:9001"
    );
    Ok(())
}

#[test]
fn the_camera_gets_the_renderer_port_and_the_video_device() -> TestResult {
    let configuration = Configuration::parse(CONFIGURED)?;
    let camera = configuration.virtual_camera_endpoints(9222);
    assert_eq!(camera.devtools_port, 9222);
    assert_eq!(camera.renderer_port, 9003);
    assert_eq!(camera.video_device, "/dev/video20");
    Ok(())
}
