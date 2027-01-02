use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, ValueEnum};

use crate::support::runtime::session_directory;

const INITIATIVE_FILE: &str = "speaks-first";

#[derive(Args)]
pub(crate) struct InitiativeOptions {
    wanted: Option<Wanted>,
}

#[derive(Clone, Copy, ValueEnum)]
enum Wanted {
    On,
    Off,
}

fn file() -> PathBuf {
    session_directory().join(INITIATIVE_FILE)
}

pub(crate) fn is_on() -> bool {
    file().exists()
}

fn turn_on() -> io::Result<()> {
    fs::create_dir_all(session_directory())?;
    fs::write(file(), "")
}

fn turn_off() -> io::Result<()> {
    match fs::remove_file(file()) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

pub(crate) fn run(options: &InitiativeOptions) -> io::Result<ExitCode> {
    match options.wanted {
        Some(Wanted::On) => turn_on()?,
        Some(Wanted::Off) => turn_off()?,
        None => {}
    }
    let state = if is_on() { "on" } else { "off" };
    writeln!(io::stdout().lock(), "{state}")?;
    Ok(ExitCode::SUCCESS)
}
