use std::io;
use std::process::{Command, Stdio};

use crate::support::configuration::Configuration;
#[cfg(target_os = "macos")]
use crate::wake::LocalCapture;

#[cfg(target_os = "macos")]
pub(crate) fn start_renderer(configuration: &Configuration) -> io::Result<()> {
    crate::mac::start_renderer(configuration)
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn start_renderer(configuration: &Configuration) -> io::Result<()> {
    crate::talk::start_renderer(configuration)
}

pub(crate) fn show_page(page: &str, configuration: &Configuration) -> io::Result<()> {
    let url = format!("http://127.0.0.1:{}/{page}", configuration.ports.renderer);
    let opener: &[&str] = if cfg!(target_os = "macos") {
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

#[cfg(not(target_os = "macos"))]
pub(crate) fn leave_stage(_: &Configuration) -> io::Result<()> {
    Ok(())
}

#[cfg(target_os = "macos")]
pub(crate) fn leave_stage(configuration: &Configuration) -> io::Result<()> {
    if is_in_use()? || crate::mac::LaunchdCapture::on_this_mac().listening() {
        return Ok(());
    }
    crate::mac::stop_renderer(configuration)
}

#[cfg(target_os = "macos")]
pub(crate) fn is_in_use() -> io::Result<bool> {
    Ok(crate::play::table_is_open() || crate::desktop::is_standing()?)
}
