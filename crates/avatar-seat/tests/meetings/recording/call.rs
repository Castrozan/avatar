use avatar_seat::meetings::recording::call::CallWatch;
use proptest::prelude::*;

fn ends_after(polls: &[bool]) -> Vec<bool> {
    let mut watch = CallWatch::default();
    polls.iter().map(|in_call| watch.poll(*in_call)).collect()
}

proptest! {
    #[test]
    fn never_ends_before_joining(absent in 0usize..20) {
        prop_assert!(ends_after(&vec![false; absent]).iter().all(|ended| !ended));
    }

    #[test]
    fn ends_on_the_third_poll_without_the_call(present in 1usize..10, absent in 0usize..10) {
        let mut polls = vec![true; present];
        polls.extend(vec![false; absent]);
        let ended = ends_after(&polls);
        prop_assert_eq!(ended.last().copied().unwrap_or(false), absent >= 3);
    }

    #[test]
    fn rejoining_resets_the_count(prefix in proptest::collection::vec(any::<bool>(), 0..20)) {
        let mut polls = prefix;
        polls.extend([true, false, false]);
        prop_assert!(!ends_after(&polls).last().copied().unwrap_or(true));
    }
}
