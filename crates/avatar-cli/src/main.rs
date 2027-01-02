use std::process::ExitCode;

mod chat;
mod daemons;
mod desktop;
mod doctor;
mod holder;
mod initiative;
mod mac;
mod play;
mod stage;
mod start;
mod support;
mod talk;
mod tools;
mod wake;

fn main() -> ExitCode {
    support::cli::run()
}
