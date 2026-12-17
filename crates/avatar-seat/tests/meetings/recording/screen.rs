use avatar_seat::meetings::recording::screen::{ScreenWatch, mean_absolute_difference};
use proptest::prelude::*;

const SIZE: usize = 32 * 18;

fn watch_all(frames: &[Vec<u8>]) -> Vec<bool> {
    let mut watch = ScreenWatch::default();
    let frames = frames.iter();
    frames.map(|frame| watch_one(&mut watch, frame)).collect()
}

fn watch_one(watch: &mut ScreenWatch, frame: &[u8]) -> bool {
    let capture = watch.see(Some(frame));
    if capture {
        watch.saved(frame);
    }
    capture
}

proptest! {
    #[test]
    fn constant_sequence_captures_once(shade in any::<u8>(), count in 2usize..20) {
        let captures = watch_all(&vec![vec![shade; SIZE]; count]);
        prop_assert_eq!(captures.iter().filter(|capture| **capture).count(), 1);
    }

    #[test]
    fn never_captures_an_unstable_frame(shades in proptest::collection::vec(any::<u8>(), 1..20)) {
        let frames: Vec<Vec<u8>> = shades.iter().map(|shade| vec![*shade; SIZE]).collect();
        let captures = watch_all(&frames);
        for (index, _) in captures.iter().enumerate().filter(|(_, capture)| **capture) {
            let previous = index.checked_sub(1).map(|earlier| &frames[earlier]);
            prop_assert!(previous.is_some_and(|earlier| mean_absolute_difference(earlier, &frames[index]) < 2.0));
        }
    }

    #[test]
    fn waits_for_a_real_change_after_capture(shades in proptest::collection::vec(any::<u8>(), 1..20)) {
        let frames: Vec<Vec<u8>> = shades.iter().map(|shade| vec![*shade; SIZE]).collect();
        let captures = watch_all(&frames);
        let captured: Vec<&Vec<u8>> = frames.iter().zip(&captures).filter(|(_, capture)| **capture).map(|(frame, _)| frame).collect();
        for pair in captured.windows(2) {
            prop_assert!(mean_absolute_difference(pair[0], pair[1]) > 7.0);
        }
    }

    #[test]
    fn a_missing_frame_resets_stability(shade in any::<u8>()) {
        let mut watch = ScreenWatch::default();
        let frame = vec![shade; SIZE];
        watch.see(Some(&frame));
        watch.see(None);
        prop_assert!(!watch.see(Some(&frame)));
    }
}
