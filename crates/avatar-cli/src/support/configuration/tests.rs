use std::error::Error;
use std::path::{Path, PathBuf};

use super::{Configuration, Role};

type TestResult = Result<(), Box<dyn Error>>;

const KIRA: &str = r#"{
  "machine": {"name": "kira", "role": "remote", "host": "chise", "peers": ["chise"],
              "browser_application": "Google Chrome"},
  "assets": {"seat_page": "/store/seat", "ordinary_words": ["/store/words"]},
  "voice": {"cloud_voice": "nova"},
  "ports": {"websocket": 9000},
  "discord": {"bot_token_file": "/run/token", "listener_user_id": "42"},
  "programs": {"search_path": ["/store/bin"]}
}"#;

#[test]
fn the_defaults_are_a_host_on_the_usual_ports_and_camera() {
    let defaults = Configuration::default();
    let ports = defaults.ports;
    let observed = (
        defaults.machine.role,
        ports.websocket,
        ports.http,
        ports.renderer,
    );
    assert_eq!(observed, (Role::Host, 8765, 8766, 3000));
    assert_eq!(defaults.camera.device, Path::new("/dev/video10"));
}

#[test]
fn the_machine_section_names_the_role_host_and_peers() -> TestResult {
    let machine = Configuration::parse(KIRA)?.machine;
    assert_eq!(machine.role, Role::Remote);
    assert_eq!(machine.host.as_deref(), Some("chise"));
    assert_eq!(machine.peers, ["chise"]);
    Ok(())
}

#[test]
fn asset_and_voice_sections_keep_defaults_for_what_they_omit() -> TestResult {
    let configuration = Configuration::parse(KIRA)?;
    let assets = &configuration.assets;
    assert_eq!(assets.seat_page, Some(PathBuf::from("/store/seat")));
    assert_eq!(assets.ordinary_words, [PathBuf::from("/store/words")]);
    let voice = &configuration.voice;
    assert_eq!(
        (voice.cloud_voice.as_str(), voice.cloud_language.as_str()),
        ("nova", "pt-br")
    );
    Ok(())
}

#[test]
fn the_ports_section_overrides_only_the_ports_it_names() -> TestResult {
    let ports = Configuration::parse(KIRA)?.ports;
    let observed = (ports.websocket, ports.http, ports.renderer);
    assert_eq!(observed, (9000, 8766, 3000));
    Ok(())
}

#[test]
fn the_discord_section_names_the_token_file_and_the_listener() -> TestResult {
    let discord = Configuration::parse(KIRA)?
        .discord
        .ok_or("no discord section")?;
    assert_eq!(discord.bot_token_file, PathBuf::from("/run/token"));
    assert_eq!(discord.listener_user_id, "42");
    Ok(())
}

#[test]
fn the_programs_section_lists_the_search_path() -> TestResult {
    let programs = Configuration::parse(KIRA)?.programs;
    assert_eq!(programs.search_path, [PathBuf::from("/store/bin")]);
    assert!(Configuration::default().programs.search_path.is_empty());
    Ok(())
}

#[test]
fn the_rendered_configuration_reads_back_unchanged() -> TestResult {
    let configuration = Configuration::parse(KIRA)?;
    assert_eq!(
        Configuration::parse(&configuration.render()?)?,
        configuration
    );
    Ok(())
}

#[test]
fn the_meeting_browser_directory_is_unset_until_the_file_names_it() -> TestResult {
    assert_eq!(Configuration::default().meeting.browser_directory, None);
    let named = Configuration::parse(
        r#"{"meeting": {"browser_directory": "/home/user/.config/chrome-global"}}"#,
    )?;
    assert_eq!(
        named.meeting.browser_directory.as_deref(),
        Some(Path::new("/home/user/.config/chrome-global"))
    );
    Ok(())
}
