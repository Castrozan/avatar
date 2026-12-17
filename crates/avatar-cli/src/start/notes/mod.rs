mod chrome;
mod hearing;
mod notebook;
mod pace;
mod pages;
mod record;
mod room;
mod run;

use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Subcommand};

use crate::support::configuration::Configuration;
use room::{ListenProgramRoom, MacNotesRoom};

#[derive(Args)]
pub(crate) struct NotesOptions {
    #[command(subcommand)]
    action: NotesAction,
}

#[derive(Subcommand)]
enum NotesAction {
    #[command(about = "Hear the call without speaking and write notes until it ends")]
    Start(NotesStart),
    #[command(about = "End the running note taker")]
    Stop,
}

#[derive(Args)]
struct NotesStart {
    #[arg(
        long,
        help = "Directory that receives the digests and the screen captures"
    )]
    output: PathBuf,
    #[arg(long, help = "Language code of the call, such as pt or en")]
    language: Option<String>,
    #[arg(long, default_value_t = 120.0, help = "Seconds between digests")]
    interval: f64,
    #[arg(
        long,
        default_value_t = 4.0,
        help = "Seconds between readings of the call page"
    )]
    poll: f64,
}

pub(crate) fn run(options: &NotesOptions) -> ExitCode {
    run::carry_out(&options.action, &mut ListenProgramRoom)
}

pub(crate) fn run_on_mac(
    options: &NotesOptions,
    configuration: &Configuration,
) -> io::Result<ExitCode> {
    let mut room = MacNotesRoom::new(crate::mac::room(configuration)?);
    Ok(run::carry_out(&options.action, &mut room))
}
