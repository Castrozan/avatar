use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::{Configuration, DiscordConfiguration, Role, configuration_file};

const KIRA: &str = r#"{
  "machine": {"name": "kira", "role": "remote", "host": "chise", "peers": ["chise"],
              "browser_application": "Google Chrome"},
  "assets": {"seat_page": "/store/seat", "ordinary_words": ["/store/words"]},
  "voice": {"cloud_voice": "nova"},
  "ports": {"websocket": 9000},
  "discord": {"bot_token_file": "/run/token", "listener_user_id": "42"}
}"#;

#[test]
fn a_machine_without_a_file_runs_as_a_host_with_the_default_ports() {
    let directory = tempfile::tempdir().unwrap();
    let configuration = Configuration::load_from(&directory.path().join("absent.json")).unwrap();
    assert_eq!(configuration, Configuration::default());
    assert_eq!(configuration.machine.role, Role::Host);
    assert_eq!(configuration.ports.http, 8766);
    assert_eq!(configuration.camera.device, Path::new("/dev/video10"));
}

#[test]
fn every_section_reads_its_values_and_keeps_defaults_for_the_rest() {
    let configuration = Configuration::parse(KIRA).unwrap();
    assert_eq!(configuration.machine.role, Role::Remote);
    assert_eq!(configuration.machine.host.as_deref(), Some("chise"));
    assert_eq!(configuration.machine.peers, ["chise"]);
    assert_eq!(
        configuration.assets.seat_page,
        Some(PathBuf::from("/store/seat"))
    );
    assert_eq!(
        configuration.assets.ordinary_words,
        [PathBuf::from("/store/words")]
    );
    assert_eq!(configuration.voice.cloud_voice, "nova");
    assert_eq!(configuration.voice.cloud_language, "pt-br");
    assert_eq!(
        (configuration.ports.websocket, configuration.ports.renderer),
        (9000, 3000)
    );
    let discord = DiscordConfiguration {
        bot_token_file: PathBuf::from("/run/token"),
        listener_user_id: "42".to_owned(),
    };
    assert_eq!(configuration.discord, Some(discord));
}

#[test]
fn a_misspelled_key_is_refused_with_the_file_named() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("config.json");
    std::fs::write(&file, r#"{"machine": {"rol": "host"}}"#).unwrap();
    let error = Configuration::load_from(&file).unwrap_err().to_string();
    assert!(error.starts_with(&file.display().to_string()), "{error}");
    assert!(error.contains("rol"), "{error}");
}

#[test]
fn the_rendered_configuration_reads_back_unchanged() {
    let configuration = Configuration::parse(KIRA).unwrap();
    let rendered = configuration.render().unwrap();
    assert_eq!(Configuration::parse(&rendered).unwrap(), configuration);
}

#[test]
fn the_file_lives_under_the_configuration_home_or_else_under_home() {
    let home = Some(OsString::from("/home/user"));
    let chosen = configuration_file(Some(OsString::from("/xdg")), home.clone());
    assert_eq!(chosen, Path::new("/xdg/avatar/config.json"));
    let relative = configuration_file(Some(OsString::from("relative")), home.clone());
    assert_eq!(relative, Path::new("/home/user/.config/avatar/config.json"));
    assert_eq!(configuration_file(None, home), relative);
}
