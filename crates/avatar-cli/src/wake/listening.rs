use std::io;
use std::process::ExitCode;

use avatar_adapters::microphone::ParecMicrophone;
use avatar_assets::AssetLocations;
use avatar_routing::names::vocabulary::frequency_ranks;
use avatar_wake::addressing::{AddressingState, Language};
use avatar_wake::listener::{Boundaries, ConversationSeat, Microphone, WakeListener};

use super::machine::Machine;
use crate::daemons::listener::models::load_voice_activity;
use crate::tools::report;

fn addressing(
    locations: &AssetLocations,
    agent_language: Option<Language>,
) -> AddressingState {
    AddressingState {
        vocabulary: frequency_ranks(locations),
        agent_language,
        ..AddressingState::default()
    }
}

fn listener_of(machine: &Machine, dry_run: bool) -> io::Result<WakeListener> {
    let locations = machine.configuration().asset_locations();
    let voice_activity = load_voice_activity(machine.configuration())?;
    Ok(WakeListener::new(
        dry_run,
        addressing(&locations, machine.configuration().voice.agent_language),
        voice_activity,
    ))
}

pub(super) fn run(machine: &Machine, dry_run: bool) -> ExitCode {
    let mut microphone = ParecMicrophone::new("parec");
    listen(machine, machine, &mut microphone, dry_run)
}

pub(crate) fn listen(
    machine: &Machine,
    seat: &dyn ConversationSeat,
    microphone: &mut dyn Microphone,
    dry_run: bool,
) -> ExitCode {
    let mut listener = match listener_of(machine, dry_run) {
        Ok(listener) => listener,
        Err(error) => return report(&error),
    };
    let boundaries = Boundaries {
        effects: machine,
        seat,
    };
    loop {
        listener.advance(boundaries, microphone);
    }
}
