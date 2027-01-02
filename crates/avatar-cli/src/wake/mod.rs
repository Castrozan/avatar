use std::io;
use std::process::ExitCode;

use clap::Args;

use crate::support::configuration::Configuration;

pub(crate) mod archive;
mod listening;
pub(crate) mod machine;
mod query;

pub(crate) use listening::listen;
pub(crate) use machine::{LocalCapture, Machine, exit_status, on_host};

#[derive(Args)]
pub(crate) struct WakeOptions {
    #[arg(
        long,
        help = "Report what would be delivered without delivering or handing over"
    )]
    dry_run: bool,
    #[arg(long, help = "Print this machine's live sessions as JSON")]
    sessions: bool,
    #[arg(long, help = "Print the conversation this machine is holding as JSON")]
    conversation: bool,
    #[arg(
        long,
        help = "Claim the wake for this pane on behalf of --room; exit 0 if won"
    )]
    claim: Option<String>,
    #[arg(long, help = "The room a --claim is made for")]
    room: Option<String>,
    #[arg(
        long,
        requires = "claim",
        help = "Refuse the --claim when a call here heard the room within this many seconds"
    )]
    heard_within: Option<f64>,
}

enum Mode<'options> {
    Conversation,
    Claim(&'options str),
    Sessions,
    Listen,
}

impl WakeOptions {
    fn mode(&self) -> Mode<'_> {
        let claim = self.claim.as_deref().filter(|pane| !pane.is_empty());
        match (self.conversation, claim, self.sessions) {
            (true, ..) => Mode::Conversation,
            (_, Some(pane), ..) => Mode::Claim(pane),
            (_, _, true) => Mode::Sessions,
            _ => Mode::Listen,
        }
    }
}

pub(crate) fn run(options: &WakeOptions, configuration: &Configuration) -> io::Result<ExitCode> {
    let machine = Machine::on_this_machine(configuration)?;
    dispatch(options, &machine, listening::run)
}

pub(crate) fn dispatch(
    options: &WakeOptions,
    machine: &Machine,
    listen: impl FnOnce(&Machine, bool) -> ExitCode,
) -> io::Result<ExitCode> {
    match options.mode() {
        Mode::Conversation => query::conversation(machine),
        Mode::Claim(pane) => {
            let from = (options.room.as_deref(), options.heard_within);
            query::claim(machine, pane, from)
        }
        Mode::Sessions => query::sessions(machine),
        Mode::Listen => Ok(listen(machine, options.dry_run)),
    }
}
