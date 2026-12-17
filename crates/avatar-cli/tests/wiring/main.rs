mod daemon;
mod doctor;
mod holder;
mod listen;
mod mac_talk;
mod mac_wake;
mod start;
mod talk;
mod wake;

use std::error::Error;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Output, Stdio};

pub(crate) const RUNTIME_DIRECTORY: &str = if cfg!(target_os = "macos") {
    "Library/Caches/avatar"
} else {
    "run/avatar"
};

const DEFAULT_CONFIGURATION: &str = r#"{"machine": {"name": "testroom"}}"#;

pub(crate) type TestResult = Result<(), Box<dyn Error>>;

pub(crate) struct Machine {
    pub(crate) home: tempfile::TempDir,
}

impl Machine {
    pub(crate) fn with_tools(tools: &[(&str, &str)]) -> Result<Self, Box<dyn Error>> {
        let home = tempfile::tempdir()?;
        fs::create_dir_all(home.path().join("bin"))?;
        fs::create_dir_all(home.path().join(RUNTIME_DIRECTORY))?;
        let machine = Self { home };
        machine.configure(DEFAULT_CONFIGURATION)?;
        tools
            .iter()
            .try_for_each(|(name, body)| machine.install(name, body))?;
        Ok(machine)
    }

    pub(crate) fn install(&self, name: &str, body: &str) -> TestResult {
        let path = self.home.path().join("bin").join(name);
        fs::write(&path, format!("#!/bin/sh\n{body}\n"))?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755))?;
        Ok(())
    }

    pub(crate) fn configure(&self, configuration: &str) -> TestResult {
        let directory = self.path(".config/avatar");
        fs::create_dir_all(&directory)?;
        fs::write(directory.join("config.json"), configuration)?;
        Ok(())
    }

    pub(crate) fn path(&self, relative: &str) -> std::path::PathBuf {
        self.home.path().join(relative)
    }

    pub(crate) fn runtime(&self) -> std::path::PathBuf {
        self.path(RUNTIME_DIRECTORY)
    }

    pub(crate) fn wake_log(&self) -> Result<String, Box<dyn Error>> {
        Ok(fs::read_to_string(self.path("state/avatar/wake.log"))?)
    }

    pub(crate) fn run(&self, arguments: &[&str]) -> Result<Output, Box<dyn Error>> {
        Ok(self.command(arguments).output()?)
    }

    pub(crate) fn command_with_system_tools(&self, arguments: &[&str]) -> Command {
        let mut command = self.command(arguments);
        let inherited = std::env::var("PATH").unwrap_or_default();
        command.env(
            "PATH",
            format!("{}:{inherited}", self.path("bin").display()),
        );
        command
    }

    pub(crate) fn command(&self, arguments: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_avatar"));
        command.args(arguments).env_clear().stdin(Stdio::null());
        command.envs(self.environment());
        command
    }

    fn environment(&self) -> [(&'static str, std::path::PathBuf); 4] {
        [
            ("PATH", self.path("bin")),
            ("HOME", self.home.path().to_path_buf()),
            ("XDG_RUNTIME_DIR", self.path("run")),
            ("XDG_STATE_HOME", self.path("state")),
        ]
    }
}

pub(crate) fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn the_binary_runs_with_the_configuration_found_under_home() -> TestResult {
    let machine = Machine::with_tools(&[])?;
    machine.configure(r#"{"machine": {"role": "remote", "host": "chise"}}"#)?;
    let output = machine.run(&["config"])?;
    let printed: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    assert_eq!(printed["machine"]["role"], "remote");
    assert_eq!(printed["machine"]["host"], "chise");
    assert_eq!(printed["ports"]["websocket"], 8765);
    Ok(())
}
