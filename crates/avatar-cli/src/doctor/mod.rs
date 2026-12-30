use std::io::{self, Write};
use std::process::ExitCode;

use avatar_adapters::commands::{DoctorCommands, Programs};
use avatar_doctor::doctor::{
    Finding, LocalPageProbe, all_healthy, host_report, mac_report, rendered_json, rendered_text,
};
use clap::Args;

pub(crate) mod heard;
pub(crate) mod switch_latency;
use avatar_listening::listener::speaker_identity::RoomHearing;
use nix::unistd::getuid;

use crate::daemons::listener::{chosen_names, listened_profiles, voice_profiles};
use crate::support::configuration::Configuration;
use crate::support::runtime::session_directory;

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

fn heard_names(configuration: &Configuration) -> Result<Vec<String>, String> {
    let hearing = RoomHearing::chosen(&session_directory()).map_err(|error| error.to_string())?;
    let names = chosen_names(&hearing, &configuration.voice.listen_only_to);
    if !names.is_empty() {
        listened_profiles(&voice_profiles(), names)?;
    }
    Ok(names.to_vec())
}

fn room_voices(configuration: &Configuration) -> Option<Finding> {
    let heard = heard_names(configuration);
    let detail = match &heard {
        Ok(names) if names.is_empty() => return None,
        Ok(names) => format!("hears only {}", names.join(", ")),
        Err(reason) => format!("hears everyone: {reason}"),
    };
    Some(Finding::new("room voices", heard.is_ok(), detail))
}

pub(crate) fn run_on_host(
    options: &DoctorOptions,
    configuration: &Configuration,
) -> io::Result<ExitCode> {
    let runner = DoctorCommands::new(Programs::on_path());
    let mut findings = host_report(&runner);
    findings.extend(room_voices(configuration));
    report(options, &findings)
}

pub(crate) fn run_on_mac(
    options: &DoctorOptions,
    configuration: &Configuration,
) -> io::Result<ExitCode> {
    let runner = DoctorCommands::new(Programs::on_path());
    let probe = LocalPageProbe::default();
    let mut findings = mac_report(&runner, &probe, getuid().as_raw());
    findings.extend(room_voices(configuration));
    report(options, &findings)
}
