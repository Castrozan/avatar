use avatar_discord::mixing::{Audience, FRAME_SAMPLES, Speaker, frame_bytes, heard, mix, speaker};
use proptest::prelude::*;

use super::identifier;

const SPEAKERS: [Speaker; 4] = [
    Speaker::Listener,
    Speaker::Person,
    Speaker::Bot,
    Speaker::Unknown,
];

fn voice() -> impl Strategy<Value = Vec<i16>> {
    prop::collection::vec(any::<i16>(), 0..(FRAME_SAMPLES * 2))
}

fn sample(voice: &[i16], position: usize) -> i16 {
    voice.get(position).copied().unwrap_or_default()
}

fn expected(speaker: Speaker, audience: Audience) -> bool {
    speaker == Speaker::Listener || (speaker == Speaker::Person && audience == Audience::Everyone)
}

#[test]
fn only_people_are_heard_and_only_the_listener_while_a_clip_plays() {
    for audience in [Audience::Everyone, Audience::ListenerOnly] {
        let heard_now = SPEAKERS.map(|speaker| heard(speaker, audience));
        assert_eq!(
            heard_now,
            SPEAKERS.map(|speaker| expected(speaker, audience))
        );
    }
}

#[test]
fn an_unmapped_voice_has_no_known_speaker() {
    assert_eq!(speaker(None, identifier(1), |_| false), Speaker::Unknown);
}

proptest! {
    #[test]
    fn nobody_speaking_mixes_to_silence(_seed in any::<u8>()) {
        prop_assert_eq!(mix(Vec::<&[i16]>::new()), [0_i16; FRAME_SAMPLES]);
    }

    #[test]
    fn one_voice_is_carried_unchanged_within_one_frame(voice in voice()) {
        let frame = mix([voice.as_slice()]);
        for (position, mixed) in frame.iter().enumerate() {
            prop_assert_eq!(*mixed, sample(&voice, position));
        }
    }

    #[test]
    fn two_voices_add_without_wrapping_in_either_order(first in voice(), second in voice()) {
        let frame = mix([first.as_slice(), second.as_slice()]);
        prop_assert_eq!(frame, mix([second.as_slice(), first.as_slice()]));
        for (position, mixed) in frame.iter().enumerate() {
            let sum = sample(&first, position).saturating_add(sample(&second, position));
            prop_assert_eq!(*mixed, sum);
        }
    }

    #[test]
    fn a_frame_is_written_as_little_endian_samples(voice in voice()) {
        let bytes = frame_bytes(&voice);
        let read = bytes.chunks_exact(2).map(|pair| i16::from_le_bytes([pair[0], pair[1]]));
        prop_assert_eq!(read.collect::<Vec<_>>(), voice);
    }

    #[test]
    fn the_listener_is_the_listener_even_when_listed_as_a_bot(user in 0_u64..8, bot in any::<bool>()) {
        let known = speaker(Some(identifier(user)), identifier(user), |_| bot);
        prop_assert_eq!(known, Speaker::Listener);
    }

    #[test]
    fn anyone_else_is_a_bot_or_a_person(user in 1_u64..8, bot in any::<bool>()) {
        let known = speaker(Some(identifier(user)), identifier(0), |_| bot);
        prop_assert_eq!(known, if bot { Speaker::Bot } else { Speaker::Person });
    }
}
