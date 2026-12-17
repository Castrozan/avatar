use avatar_assets::AssetLocations;
use avatar_floor::addressee::Addressee;
use avatar_floor::quiet::Seat;
use avatar_live::boundaries::{HolderLookup, NameHearing};
use avatar_live::conversation::{Admission, Attention};
use avatar_live::events::LiveEvent;
use avatar_routing::hearing::wake_phrase::sessions_heard_anywhere;
use avatar_routing::names::session::Session;
use avatar_routing::names::vocabulary::{Vocabulary, frequency_ranks};

use crate::daemons::live::records::{RoomHolder, StandardOutput};

pub(crate) struct HolderNames {
    holders: RoomHolder,
    vocabulary: Option<Vocabulary>,
}

fn session_of(holder: Addressee) -> Session {
    Session {
        servant: holder.servant,
        pane: holder.pane,
        host: holder.host,
    }
}

impl NameHearing for HolderNames {
    fn hears_the_holder(&mut self, line: &str) -> bool {
        let holder = self.holders.current().map(session_of);
        let sessions: Vec<Session> = holder.into_iter().collect();
        !sessions_heard_anywhere(line, &sessions, self.vocabulary.as_ref()).is_empty()
    }
}

pub(crate) struct SeatAttention(Option<Attention<HolderNames, StandardOutput>>);

fn call_attention(
    holders: RoomHolder,
    locations: &AssetLocations,
) -> Attention<HolderNames, StandardOutput> {
    let names = HolderNames {
        holders,
        vocabulary: frequency_ranks(locations),
    };
    Attention::new(names, StandardOutput)
}

impl SeatAttention {
    pub(crate) fn of(seat: Seat, holders: RoomHolder, locations: &AssetLocations) -> Self {
        Self((seat == Seat::Discord).then(|| call_attention(holders, locations)))
    }

    pub(crate) fn admit(&mut self, event: LiveEvent, now: f64) -> Admission {
        match &mut self.0 {
            Some(attention) => attention.admit(event, now),
            None => Admission::Admitted(event),
        }
    }

    pub(crate) fn expect_an_answer(&mut self, now: f64) {
        let attention = self.0.iter_mut();
        attention.for_each(|attention| attention.expect_an_answer(now));
    }
}
