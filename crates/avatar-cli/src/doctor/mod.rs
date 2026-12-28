use std::io::{self, Write};
use std::process::ExitCode;

use avatar_adapters::commands::{DoctorCommands, Programs};
use avatar_doctor::doctor::{
    Finding, LocalPageProbe, all_healthy, host_report, mac_report, rendered_json, rendered_text,
};
use clap::Args;

pub(crate) mod switch_latency;
use nix::unistd::getuid;

#[derive(Args)]
pub(crate) struct DoctorOptions {
    #[arg(long, help = "Print the findings as one JSON array")]
    json: bool,
}

fn rendered(findings: &[Finding], as_json: bool) -> String {
    if as_json {
        return rendered_json(findings).unwrap_or_else(|error| error.to_string());
    }
    rendered_text(findings)
}

fn report(options: &DoctorOptions, findings: &[Finding]) -> io::Result<ExitCode> {
    writeln!(io::stdout().lock(), "{}", rendered(findings, options.json))?;
    Ok(if all_healthy(findings) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

pub(crate) fn run_on_host(options: &DoctorOptions) -> io::Result<ExitCode> {
    let runner = DoctorCommands::new(Programs::on_path());
    report(options, &host_report(&runner))
}

pub(crate) fn run_on_mac(options: &DoctorOptions) -> io::Result<ExitCode> {
    let runner = DoctorCommands::new(Programs::on_path());
    let probe = LocalPageProbe::default();
    report(options, &mac_report(&runner, &probe, getuid().as_raw()))
}
