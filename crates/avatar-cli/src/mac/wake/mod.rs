use std::io;
use std::process::ExitCode;

use avatar_adapters::microphone::ParecMicrophone;

mod capture;

pub(crate) use capture::LaunchdCapture;

use crate::support::configuration::Configuration;
use crate::tools::report;
use crate::wake::{Machine, WakeOptions, dispatch, listen};

fn microphone() -> io::Result<ParecMicrophone> {
    let relay = ["mac", "microphone"].map(str::to_owned).to_vec();
    Ok(ParecMicrophone::relaying(std::env::current_exe()?, relay))
}

fn listen_here(machine: &Machine, dry_run: bool) -> io::Result<ExitCode> {
    let mut relay = microphone()?;
    Ok(listen(machine, machine, &mut relay, dry_run))
}

fn listen_or_report(machine: &Machine, dry_run: bool) -> ExitCode {
    listen_here(machine, dry_run).unwrap_or_else(|error| report(&error))
}

pub(crate) fn run(options: &WakeOptions, configuration: &Configuration) -> io::Result<ExitCode> {
    let capture = Box::new(LaunchdCapture::on_this_mac());
    let machine = Machine::capturing_with(capture, configuration)?;
    dispatch(options, &machine, listen_or_report)
}
