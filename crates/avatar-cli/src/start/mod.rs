use std::io::{self, Write};
use std::process::ExitCode;

use avatar_seat::edges::{HttpProbe, SystemClock, SystemProcesses};
use avatar_seat::meetings::StandardOutput;
use avatar_seat::meetings::readiness::SystemReadiness;
use avatar_seat::meetings::start::{StartEdges, start};
use clap::Args;

use crate::support::configuration::Configuration;

pub(crate) mod listen;
pub(crate) mod meeting;

#[derive(Args)]
pub(crate) struct StartOptions {
    #[arg(
        long,
        help = "Start fresh virtual meeting devices without physical capture; refuse an existing runtime"
    )]
    pub(crate) virtual_only: bool,
}

fn readiness<'edges>(
    processes: &'edges SystemProcesses,
    health: &'edges HttpProbe,
) -> SystemReadiness<'edges> {
    SystemReadiness {
        processes,
        control_health: health,
    }
}

fn edges<'edges>(
    processes: &'edges SystemProcesses,
    readiness: &'edges SystemReadiness<'edges>,
    clock: &'edges SystemClock,
) -> StartEdges<'edges> {
    StartEdges {
        processes,
        clock,
        readiness,
        output: &StandardOutput,
    }
}

pub(crate) fn run(options: &StartOptions, configuration: &Configuration) -> ExitCode {
    let processes = SystemProcesses;
    let health = HttpProbe {
        port: configuration.ports.http,
    };
    let readiness = readiness(&processes, &health);
    let clock = SystemClock::new();
    let edges = edges(&processes, &readiness, &clock);
    finish(start(&edges, options.virtual_only))
}

fn finish(outcome: Result<(), impl std::fmt::Display>) -> ExitCode {
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            let _ = writeln!(io::stderr(), "{failure}");
            ExitCode::FAILURE
        }
    }
}
