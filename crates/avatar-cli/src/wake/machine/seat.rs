use std::fs;

use avatar_adapters::commands::is_listening;
use avatar_conversation::talk::ports::Floor;
use avatar_conversation::talk::state::seat::configured;
use avatar_floor::addressee::Addressee as StoredAddressee;
use avatar_floor::addressee::{Addressee, current};
use avatar_floor::channel::{
    AddressedTo, Joined, Spoken, advance, join, joined_before, judged_through, note, spoken_between,
};
use avatar_floor::floor::{RemoteAgent, follow_session};
use avatar_floor::quiet::{Entry, ListenerPurpose, Seat};
use avatar_listening::conversation_state::ListenerPurpose as StoredPurpose;
use avatar_wake::listener::{Boundary, BoundaryFailure, ConversationSeat, opening_as};

use super::Machine;
use super::commands::{exit_status, unavailable};
use super::transcript::entries;

const OPEN: [&str; 2] = ["avatar", "open"];
const OPEN_SECONDS: u64 = 120;
const SPEECH_MARKER: &str = "speech-in-progress";

fn purpose_of(stored: StoredPurpose) -> ListenerPurpose {
    match stored {
        StoredPurpose::Conversation => ListenerPurpose::Conversation,
        StoredPurpose::Meeting => ListenerPurpose::Meeting,
        StoredPurpose::Live => ListenerPurpose::Live,
    }
}

fn stored_of(addressee: &Addressee) -> StoredAddressee {
    StoredAddressee {
        pane: addressee.pane.clone(),
        servant: addressee.servant.clone(),
        heard_through: addressee.heard_through,
        host: addressee.host.clone(),
    }
}

impl Machine {
    pub(super) fn open_conversation_seat(&self) -> Option<Seat> {
        let purpose = self.capture.live_purpose(&self.directory);
        let open = matches!(
            purpose,
            Some(StoredPurpose::Conversation | StoredPurpose::Live)
        );
        open.then(|| configured(&mut self.talk()).ok()).flatten()
    }
}

impl Machine {
    fn join_the_call(&self, addressee: &Addressee) -> Boundary<()> {
        let heard = u64::try_from(addressee.heard_through).unwrap_or_default();
        join(
            &self.directory,
            &addressee.pane,
            heard,
            addressee.host.as_deref(),
        )
        .map(drop)
        .map_err(|error| unavailable(&error))
    }
}

impl ConversationSeat for Machine {
    fn conversation_listening(&self) -> bool {
        self.capture.listening()
    }

    fn open_conversation(&self, woken: &Addressee) -> Boundary<bool> {
        let command = opening_as(woken, &OPEN.map(str::to_owned));
        exit_status(&command, OPEN_SECONDS)
            .map(|code| code == 0)
            .map_err(|error| unavailable(&error))
    }

    fn transcript_entries(&self) -> Boundary<Vec<Entry>> {
        entries(&self.directory)
    }

    fn speech_in_progress(&self) -> bool {
        fs::exists(self.directory.join(SPEECH_MARKER)).unwrap_or(false)
    }

    fn listening_purpose(&self) -> Boundary<Option<ListenerPurpose>> {
        Ok(self.capture.live_purpose(&self.directory).map(purpose_of))
    }

    fn addressee(&self) -> Boundary<Option<Addressee>> {
        current(&self.directory).map_err(|error| unavailable(&error))
    }

    fn hand_to(&self, addressee: &Addressee) -> Boundary<()> {
        let handed = self.talk().give_the_room_to(&stored_of(addressee));
        handed.map_err(|failure| BoundaryFailure::Unavailable(failure.to_string()))?;
        match self.listening_purpose()? {
            Some(ListenerPurpose::Conversation) => self.join_the_call(addressee),
            _ => Ok(()),
        }
    }

    fn session_moved(&self, from: &str, to: &str) -> Boundary<()> {
        let agent = RemoteAgent {
            pane: to.to_owned(),
            host: None,
        };
        follow_session(&self.directory, from, &agent).map_err(|error| unavailable(&error))
    }

    fn judged_through(&self) -> Boundary<u64> {
        judged_through(&self.directory).map_err(|error| unavailable(&error))
    }

    fn note_addressee(&self, sequence: u64, to: &AddressedTo) -> Boundary<()> {
        note(&self.directory, sequence, to).map_err(|error| unavailable(&error))
    }

    fn sessions_to_tell(&self, sequence: u64) -> Boundary<Vec<Joined>> {
        let mut joined =
            joined_before(&self.directory, sequence).map_err(|error| unavailable(&error))?;
        for member in &mut joined {
            member.listening = is_listening(&self.directory, &member.pane);
        }
        Ok(joined)
    }

    fn spoken(&self, since: f64, until: f64) -> Boundary<Vec<Spoken>> {
        spoken_between(&self.directory, since, until).map_err(|error| unavailable(&error))
    }

    fn note_told(&self, pane: &str, sequence: u64) -> Boundary<()> {
        advance(&self.directory, pane, sequence).map_err(|error| unavailable(&error))
    }
}
