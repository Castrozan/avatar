use std::collections::HashMap;

use avatar_discord::presence::{Snowflake, VoiceChannel, VoicePresence, VoiceStateSeen};
use proptest::prelude::*;

use super::identifier;
use super::presence::{presence, seen};

fn state() -> impl Strategy<Value = VoiceStateSeen> {
    let channel = prop::option::of(0_u64..3);
    (0_u64..3, 0_u64..4, channel).prop_map(|(guild, user, channel)| seen(guild, user, channel))
}

type Occupancy = HashMap<(Snowflake, Snowflake), Option<Snowflake>>;

fn last_seen(states: &[VoiceStateSeen]) -> Occupancy {
    let places = states
        .iter()
        .map(|state| ((state.guild, state.user), state.channel));
    places.collect()
}

fn lowest_place(last: &Occupancy, user: Snowflake) -> Option<VoiceChannel> {
    let seats = last.iter().filter(|((_, occupant), _)| *occupant == user);
    let places = seats.filter_map(|((guild, _), channel)| {
        channel.map(|channel| VoiceChannel {
            guild: *guild,
            channel,
        })
    });
    places.min_by_key(|place| place.guild)
}

fn sits_only_in(
    known: &VoicePresence,
    seat: (Snowflake, Snowflake),
    last: Option<Snowflake>,
) -> bool {
    let (guild, user) = seat;
    let channels = (0_u64..3).map(identifier);
    let agrees =
        |channel| known.occupies(user, VoiceChannel { guild, channel }) == (last == Some(channel));
    channels.into_iter().all(agrees)
}

proptest! {
    #[test]
    fn everyone_sits_where_they_were_last_seen(states in prop::collection::vec(state(), 0..24)) {
        let known = presence(&states);
        let last = last_seen(&states);
        for (seat, channel) in &last {
            prop_assert!(sits_only_in(&known, *seat, *channel));
            prop_assert_eq!(known.channel_of(seat.1), lowest_place(&last, seat.1));
        }
    }
}
