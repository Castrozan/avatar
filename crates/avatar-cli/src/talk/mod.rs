use std::process::ExitCode;

use avatar_conversation::talk::run as run_talk;
#[cfg(not(target_os = "macos"))]
use avatar_conversation::talk::surfaces::window::show_window;

mod boundaries;
mod caller;
mod host;
mod listing;
mod services;
mod system;

pub(crate) use boundaries::TalkBoundaries;
pub(crate) use caller::end_a_listening_command_with_its_caller;
pub(crate) use listing::conversation_commands;

use crate::support::configuration::Configuration;
use crate::support::runtime::session_directory;

pub(crate) fn run(arguments: &[String], configuration: &Configuration) -> ExitCode {
    end_a_listening_command_with_its_caller(arguments);
    let mut boundaries = TalkBoundaries::on_this_machine(session_directory(), configuration);
    let status = run_talk(&mut boundaries, arguments);
    ExitCode::from(u8::try_from(status).unwrap_or(1))
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn start_renderer(configuration: &Configuration) -> std::io::Result<()> {
    let mut boundaries = TalkBoundaries::on_this_machine(session_directory(), configuration);
    show_window(&mut boundaries).map_err(|failure| std::io::Error::other(failure.to_string()))
}
