use std::error::Error;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, ChildStdout, Command, Stdio};

use serde_json::{Value, json};

type TestResult = Result<(), Box<dyn Error>>;

struct Site {
    child: Child,
    address: String,
    _stdout: BufReader<ChildStdout>,
    _configuration: tempfile::TempDir,
}

fn configured(assets: &Value) -> Result<tempfile::TempDir, Box<dyn Error>> {
    let home = tempfile::tempdir()?;
    std::fs::create_dir_all(home.path().join("avatar"))?;
    let configuration = json!({"assets": assets});
    std::fs::write(
        home.path().join("avatar/config.json"),
        configuration.to_string(),
    )?;
    Ok(home)
}

impl Site {
    fn start(assets: &Value) -> Result<Self, Box<dyn Error>> {
        let configuration = configured(assets)?;
        let mut child = Command::new(env!("CARGO_BIN_EXE_avatar"))
            .args(["serve", "--address", "127.0.0.1:0"])
            .env("XDG_CONFIG_HOME", configuration.path())
            .stdout(Stdio::piped())
            .spawn()?;
        let stdout = BufReader::new(child.stdout.take().ok_or("stdout")?);
        Self::announced(child, stdout, configuration)
    }

    fn announced(
        child: Child,
        mut stdout: BufReader<ChildStdout>,
        configuration: tempfile::TempDir,
    ) -> Result<Self, Box<dyn Error>> {
        let mut line = String::new();
        stdout.read_line(&mut line)?;
        Ok(Self {
            child,
            address: line.trim().to_owned(),
            _stdout: stdout,
            _configuration: configuration,
        })
    }
}

impl Drop for Site {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn get(address: &str, headers: &str) -> Result<String, Box<dyn Error>> {
    let mut stream = TcpStream::connect(address)?;
    let request = format!(
        "GET /renderer.js HTTP/1.1\r\nHost: localhost\r\n{headers}Connection: close\r\n\r\n"
    );
    stream.write_all(request.as_bytes())?;
    let mut raw = String::new();
    stream.read_to_string(&mut raw)?;
    Ok(raw)
}

#[test]
fn serve_subcommand_tells_the_browser_never_to_keep_a_copy() -> TestResult {
    let root = tempfile::tempdir()?;
    std::fs::write(root.path().join("renderer.js"), "current")?;
    let site = Site::start(&json!({"renderer_root": root.path()}))?;
    let answer = get(&site.address, "")?;
    assert!(answer.contains("cache-control: no-store"));
    assert!(answer.ends_with("current"));
    Ok(())
}

#[test]
fn serve_subcommand_replaces_a_stale_copy_despite_identical_timestamps() -> TestResult {
    let root = tempfile::tempdir()?;
    std::fs::write(root.path().join("renderer.js"), "current")?;
    let site = Site::start(&json!({"renderer_root": root.path()}))?;
    let answer = get(
        &site.address,
        "If-Modified-Since: Thu, 01 Jan 2099 00:00:00 GMT\r\n",
    )?;
    assert!(answer.starts_with("HTTP/1.1 200"));
    assert!(answer.ends_with("current"));
    Ok(())
}

#[test]
fn serve_subcommand_serves_the_embedded_renderer_without_a_configured_root() -> TestResult {
    let data = tempfile::tempdir()?;
    let site = Site::start(&json!({"data_directory": data.path()}))?;
    let answer = get(&site.address, "")?;
    assert!(answer.starts_with("HTTP/1.1 200"));
    assert!(answer.contains("from \"three\""));
    assert!(data.path().join("renderer/index.html").is_file());
    assert!(data.path().join("renderer/portraits/jarvis.jpeg").is_file());
    Ok(())
}
