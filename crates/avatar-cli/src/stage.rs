use std::io;
use std::process::{Command, Stdio};

use crate::support::configuration::Configuration;
use crate::tools::hosts::claim_floor::show_caller;
use crate::wake::LocalCapture;

const ON_A_MAC: bool = cfg!(target_os = "macos");

fn start_renderer(configuration: &Configuration) -> io::Result<()> {
    if ON_A_MAC {
        crate::mac::start_renderer(configuration)
    } else {
        crate::talk::start_renderer(configuration)
    }
}

pub(crate) fn conversation_is_open() -> io::Result<bool> {
    let status = Command::new(std::env::current_exe()?)
        .arg("status")
        .output()?;
    let status: serde_json::Value = serde_json::from_slice(&status.stdout)?;
    Ok(status["open"] == true)
}

pub(crate) fn bring_on(configuration: &Configuration) -> io::Result<()> {
    start_renderer(configuration)?;
    if !conversation_is_open()? {
        show_caller(configuration);
    }
    Ok(())
}

pub(crate) fn show_page(page: &str, configuration: &Configuration) -> io::Result<()> {
    let url = format!("http://127.0.0.1:{}/{page}", configuration.ports.renderer);
    let opener: &[&str] = if ON_A_MAC {
        &["open", "-g"]
    } else {
        &["xdg-open"]
    };
    let opened = Command::new(opener[0])
        .args(&opener[1..])
        .arg(&url)
        .stdout(Stdio::null())
        .status()?;
    if opened.success() {
        return Ok(());
    }
    Err(io::Error::other(format!("could not open {url}")))
}

pub(crate) fn leave_stage(configuration: &Configuration) -> io::Result<()> {
    if !ON_A_MAC || is_in_use()? || crate::mac::LaunchdCapture::on_this_mac().listening() {
        return Ok(());
    }
    crate::mac::stop_renderer(configuration)
}

pub(crate) fn is_in_use() -> io::Result<bool> {
    Ok(crate::play::table_is_open() || crate::desktop::is_standing()?)
}
