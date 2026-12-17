use std::error::Error;
use std::path::PathBuf;
use std::process::{Command, Output};

use serde_json::Value;

use super::process::ControlProcess;

type TestResult = Result<(), Box<dyn Error>>;

fn fetch_health(address: &str) -> Result<Value, Box<dyn Error>> {
    use std::io::{Read, Write};
    let mut stream = std::net::TcpStream::connect(address)?;
    stream.write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")?;
    let mut raw = String::new();
    stream.read_to_string(&mut raw)?;
    let body = raw.split_once("\r\n\r\n").ok_or("no body")?.1;
    Ok(serde_json::from_str(body)?)
}

#[test]
fn control_subcommand_serves_health_on_the_http_port() -> TestResult {
    let process = ControlProcess::start()?;
    let health = fetch_health(&process.http_address)?;
    assert_eq!(health["status"], "ok");
    assert_eq!(health["state"], "idle");
    assert_eq!(health["agentConnected"], false);
    Ok(())
}

fn control_with_configuration(text: &str) -> Result<(Output, PathBuf), Box<dyn Error>> {
    let home = tempfile::tempdir()?;
    std::fs::create_dir_all(home.path().join("avatar"))?;
    let file = home.path().join("avatar/config.json");
    std::fs::write(&file, text)?;
    let output = Command::new(env!("CARGO_BIN_EXE_avatar"))
        .args(["control", "--discard-speech"])
        .env("XDG_CONFIG_HOME", home.path())
        .output()?;
    Ok((output, file))
}

#[test]
fn control_subcommand_rejects_an_invalid_port_in_the_configuration() -> TestResult {
    let (output, file) = control_with_configuration(r#"{"ports": {"websocket": "not-a-port"}}"#)?;
    assert!(!output.status.success());
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains(&file.display().to_string()), "{message}");
    Ok(())
}
