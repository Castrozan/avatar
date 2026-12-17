use std::io;
use std::process::ExitCode;

use clap::{Args, Subcommand};

use crate::support::configuration::Configuration;

mod audio;
pub(crate) mod environment;
mod hosting;
pub(crate) mod meeting;
mod room;
mod seat_holder;
mod serving;
pub(crate) mod talk;
pub(crate) mod wake;

pub(crate) use room::room;
pub(crate) use wake::LaunchdCapture;

#[derive(Args)]
pub(crate) struct MacOptions {
    #[command(subcommand)]
    action: MacAction,
}

#[derive(Subcommand)]
enum MacAction {
    #[command(about = "Hold the conversation seat page on this Mac and relay its audio")]
    Seat(hosting::SeatOptions),
    #[command(about = "Relay the wake microphone page of this Mac to standard output")]
    Microphone,
    #[command(flatten)]
    Audio(audio::AudioAction),
    #[command(
        name = "seat-holder",
        about = "Hold the tunnel to the avatar host and the meeting camera of this Mac's seat"
    )]
    SeatHolder(seat_holder::HolderOptions),
}

pub(crate) fn run(options: &MacOptions, configuration: &Configuration) -> io::Result<ExitCode> {
    match &options.action {
        MacAction::Seat(seat) => hosting::run_seat(seat, configuration),
        MacAction::Microphone => hosting::run_microphone(configuration),
        MacAction::Audio(audio) => Ok(audio::run(audio)),
        MacAction::SeatHolder(holder) => seat_holder::run(holder, configuration),
    }
}
