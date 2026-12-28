use std::io;
use std::path::PathBuf;

use avatar_assets::{Asset, resolve};
use avatar_seat::local::SeatConfig;

use crate::support::configuration::Configuration;

const HOME: &str = "HOME";

fn required_setting(value: Option<&String>, name: &str) -> io::Result<String> {
    value
        .cloned()
        .ok_or_else(|| io::Error::other(format!("{name} is not set")))
}

pub(super) fn page_directory(asset: Asset, configuration: &Configuration) -> io::Result<PathBuf> {
    resolve(asset, &configuration.asset_locations())
}

fn required_browser_application(configuration: &Configuration) -> io::Result<String> {
    let browser = configuration.machine.browser_application.as_ref();
    required_setting(browser, "machine.browser_application")
}

fn home_directory() -> io::Result<String> {
    std::env::var(HOME).map_err(|_| io::Error::other(format!("{HOME} is not set")))
}

pub(crate) fn seat_config(configuration: &Configuration) -> io::Result<SeatConfig> {
    Ok(SeatConfig {
        browser_application: required_browser_application(configuration)?,
        home: home_directory()?,
    })
}
