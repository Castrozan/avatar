use avatar_discord::presence::{
    CallStatus, VoiceChannel, VoicePresence, VoiceStateSeen, call_status,
};

use super::identifier;

const BOT: u64 = 1;
const LISTENER: u64 = 2;

fn place(guild: u64, channel: u64) -> VoiceChannel {
    VoiceChannel {
        guild: identifier(guild),
        channel: identifier(channel),
    }
}

pub(crate) fn seen(guild: u64, user: u64, channel: Option<u64>) -> VoiceStateSeen {
    VoiceStateSeen {
        guild: identifier(guild),
        user: identifier(user),
        channel: channel.map(identifier),
        bot: user == BOT,
    }
}

pub(crate) fn presence(states: &[VoiceStateSeen]) -> VoicePresence {
    let mut presence = VoicePresence::default();
    for state in states {
        presence.record(*state);
    }
    presence
}

fn status(states: &[VoiceStateSeen], call: Option<VoiceChannel>) -> CallStatus {
    call_status(
        &presence(states),
        call,
        identifier(BOT),
        identifier(LISTENER),
    )
}

const IN_THE_CALL: CallStatus = CallStatus {
    joined: true,
    listener_present: true,
};
const ALONE_IN_THE_CALL: CallStatus = CallStatus {
    joined: true,
    listener_present: false,
};

#[test]
fn the_call_is_joined_only_while_the_bot_sits_in_its_channel() {
    let together = [seen(7, BOT, Some(3)), seen(7, LISTENER, Some(3))];
    assert_eq!(status(&together, Some(place(7, 3))), IN_THE_CALL);
    assert_eq!(status(&together, None), CallStatus::default());
    let without_the_bot = status(&together[1..], Some(place(7, 3)));
    assert_eq!(without_the_bot, CallStatus::default());
}

#[test]
fn a_listener_who_left_or_moved_is_no_longer_present() {
    let moved = [seen(7, BOT, Some(3)), seen(7, LISTENER, Some(4))];
    assert_eq!(status(&moved, Some(place(7, 3))), ALONE_IN_THE_CALL);
    let left = [
        moved[0],
        seen(7, LISTENER, Some(3)),
        seen(7, LISTENER, None),
    ];
    assert_eq!(status(&left, Some(place(7, 3))), ALONE_IN_THE_CALL);
}

#[test]
fn the_listener_is_found_in_the_lowest_guild_and_nowhere_after_leaving() {
    let mut known = presence(&[seen(9, LISTENER, Some(5)), seen(4, LISTENER, Some(6))]);
    assert_eq!(known.channel_of(identifier(LISTENER)), Some(place(4, 6)));
    known.record(seen(4, LISTENER, None));
    assert_eq!(known.channel_of(identifier(LISTENER)), Some(place(9, 5)));
    known.record(seen(9, LISTENER, None));
    assert_eq!(known.channel_of(identifier(LISTENER)), None);
}

fn snapshot_applied() -> VoicePresence {
    let mut known = presence(&[seen(7, BOT, Some(3)), seen(8, LISTENER, Some(5))]);
    let snapshot = [seen(7, LISTENER, Some(4)), seen(8, 3, Some(9))];
    known.replace_guild(identifier(7), &snapshot);
    known
}

#[test]
fn a_guild_snapshot_replaces_only_that_guild() {
    let known = snapshot_applied();
    let listener = identifier(LISTENER);
    let seats = [place(7, 4), place(8, 5)].map(|place| known.occupies(listener, place));
    assert_eq!(seats, [true, true]);
    let gone = [
        known.occupies(identifier(BOT), place(7, 3)),
        known.occupies(identifier(3), place(8, 9)),
    ];
    assert_eq!(gone, [false, false]);
}

#[test]
fn a_bot_stays_known_after_it_leaves() {
    let known = snapshot_applied();
    assert_eq!(
        [BOT, LISTENER].map(|user| known.is_bot(identifier(user))),
        [true, false]
    );
}
