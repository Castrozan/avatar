use proptest::prelude::*;
use serde_json::{Value, json};

use super::super::world::World;
use super::keeping::{hear_all, nobody_listed, transcription_and_length};

proptest! {
    #[test]
    fn a_dry_run_keeps_nothing_and_changes_nothing_else(
        heard in prop::collection::vec(transcription_and_length(), 1..8),
    ) {
        let (texts, lengths): (Vec<String>, Vec<usize>) = heard.into_iter().unzip();
        let live = World::new(&nobody_listed(&texts, &Value::Null), &json!({}));
        let dry = World::new(&nobody_listed(&texts, &Value::Null), &json!({}));
        hear_all(&live, false, &lengths);
        hear_all(&dry, true, &lengths);
        prop_assert!(dry.kept.borrow().is_empty());
        prop_assert_eq!(&*dry.log.borrow(), &*live.log.borrow());
    }
}
