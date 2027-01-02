use avatar_adapters::commands::{hide_avatar_window, present_avatar_window};
use avatar_conversation::talk::TalkFailure;
use avatar_conversation::talk::ports::{
    AgentPane, Channel, ConsumerLock, Desktop, Floor, ListenerSession, ListeningRequest, Readiness,
    RoomClaim, RoomClaims, Units,
};
use avatar_floor::addressee::Addressee;
use avatar_floor::channel::{AddressedTo, Spoken};

use super::boundaries::TalkBoundaries;
use crate::tools::hosts::claim_floor::claim_the_room;

impl<Booted: Units, Listening> Units for TalkBoundaries<Booted, Listening> {
    fn unit_active(&mut self, unit: &str) -> bool {
        self.units.unit_active(unit)
    }

    fn bring_up(&mut self, target: &str, checks: &[Readiness]) -> Result<(), TalkFailure> {
        self.units.bring_up(target, checks)
    }

    fn wait_until_ready(
        &mut self,
        units: &[&str],
        checks: &[Readiness],
    ) -> Result<(), TalkFailure> {
        self.units.wait_until_ready(units, checks)
    }

    fn start(&mut self, unit: &str) -> Result<(), TalkFailure> {
        self.units.start(unit)
    }

    fn stop(&mut self, unit: &str) -> Result<(), TalkFailure> {
        self.units.stop(unit)
    }
}

impl<Booted, Listening> Desktop for TalkBoundaries<Booted, Listening> {
    fn present_avatar_window(&mut self) -> Result<(), TalkFailure> {
        present_avatar_window(self)
    }

    fn hide_avatar_window(&mut self) -> Result<(), TalkFailure> {
        hide_avatar_window(self)
    }
}

impl<Booted, Listening: ListenerSession> ListenerSession for TalkBoundaries<Booted, Listening> {
    fn begin_listening(&mut self, request: &ListeningRequest) -> Result<(), TalkFailure> {
        self.listener.begin_listening(request)
    }

    fn erase_session_records(&mut self) -> Result<(), TalkFailure> {
        self.listener.erase_session_records()
    }
}

impl<Booted, Listening> Floor for TalkBoundaries<Booted, Listening> {
    fn give_the_room_to(&mut self, addressee: &Addressee) -> Result<(), TalkFailure> {
        self.floor.give_the_room_to(addressee)
    }

    fn release_the_room(&mut self) -> Result<(), TalkFailure> {
        self.floor.release_the_room()
    }

    fn hand_to_remote_agent(&mut self, agent: &AgentPane) -> Result<bool, TalkFailure> {
        self.floor.hand_to_remote_agent(agent)
    }

    fn drop_queued_voice_lines(&mut self, addressee: &Addressee) -> Result<usize, TalkFailure> {
        self.floor.drop_queued_voice_lines(addressee)
    }
}

impl<Booted, Listening> ConsumerLock for TalkBoundaries<Booted, Listening> {
    fn acquire(&mut self, member: &str) -> Result<(), TalkFailure> {
        self.lock.acquire(member)
    }

    fn release(&mut self) {
        self.lock.release();
    }
}

impl<Booted, Listening> Channel for TalkBoundaries<Booted, Listening> {
    fn join(&mut self, member: &str, cursor: u64) -> Result<u64, TalkFailure> {
        self.channel.join(member, cursor)
    }

    fn cursor(&mut self, member: &str) -> Result<Option<u64>, TalkFailure> {
        self.channel.cursor(member)
    }

    fn advance(&mut self, member: &str, sequence: u64) -> Result<(), TalkFailure> {
        self.channel.advance(member, sequence)
    }

    fn leave(&mut self, member: &str) -> Result<usize, TalkFailure> {
        self.channel.leave(member)
    }

    fn note_spoken(&mut self, spoken: &Spoken) -> Result<(), TalkFailure> {
        self.channel.note_spoken(spoken)
    }

    fn addressed_to(&mut self, sequence: u64) -> Result<Option<AddressedTo>, TalkFailure> {
        self.channel.addressed_to(sequence)
    }
}

impl<Booted, Listening> RoomClaims for TalkBoundaries<Booted, Listening> {
    fn claim_the_room(&mut self, pane: &str) -> Result<RoomClaim, TalkFailure> {
        claim_the_room(self.files.directory(), pane, &self.caller.configuration)
            .map_err(|error| TalkFailure::new(error.to_string()))
    }
}
