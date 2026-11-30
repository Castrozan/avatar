use avatar_floor::addressee::{Addressee, hermes_pane};
use avatar_wake::arbitration::holder_presence::{HolderAbsence, HolderPresence, holder_presence};
use proptest::prelude::*;

const PANE: &str = "w1:p1";

fn holder(pane: &str, host: Option<&str>) -> Addressee {
    Addressee {
        pane: pane.to_owned(),
        servant: "Voyager".to_owned(),
        heard_through: 0,
        host: host.map(str::to_owned),
    }
}

fn listed(panes: &[&str]) -> Vec<String> {
    panes.iter().map(|pane| (*pane).to_owned()).collect()
}

fn unasked() -> Option<Vec<String>> {
    unreachable!("the pane listing is not consulted")
}

#[test]
fn a_local_holder_is_present_only_while_its_pane_runs_an_agent() {
    let local = holder(PANE, None);
    let presence = |panes: Option<Vec<String>>| holder_presence(Some(&local), || panes);
    let with_the_holder = presence(Some(listed(&["w1:p0", PANE])));
    assert_eq!(with_the_holder, HolderPresence::Present);
    assert_eq!(presence(Some(listed(&["w1:p0"]))), HolderPresence::Gone);
    assert_eq!(presence(Some(listed(&[]))), HolderPresence::Gone);
    assert_eq!(presence(None), HolderPresence::Unknown);
}

#[test]
fn holders_this_machine_cannot_see_are_never_judged() {
    let remote = holder(PANE, Some("kira"));
    let remote_presence = holder_presence(Some(&remote), unasked);
    assert_eq!(remote_presence, HolderPresence::Unknown);
    assert_eq!(holder_presence(None, unasked), HolderPresence::Unknown);
    let hermes = holder(&hermes_pane("silver"), None);
    let hermes_presence = holder_presence(Some(&hermes), unasked);
    assert_eq!(hermes_presence, HolderPresence::Present);
}

fn presences() -> impl Strategy<Value = Vec<HolderPresence>> {
    let presence = prop_oneof![
        Just(HolderPresence::Present),
        Just(HolderPresence::Gone),
        Just(HolderPresence::Unknown),
    ];
    proptest::collection::vec(presence, 0..40)
}

fn is(wanted: HolderPresence) -> impl Fn(&HolderPresence) -> bool {
    move |presence| *presence == wanted
}

fn gone_since(observed: &[HolderPresence]) -> Option<usize> {
    let seen = observed.iter().rposition(is(HolderPresence::Present));
    let after = seen.map_or(0, |index| index + 1);
    let first_gone = observed[after..].iter().position(is(HolderPresence::Gone));
    first_gone.map(|index| after + index)
}

fn seconds(index: usize) -> f64 {
    f64::from(u8::try_from(index).unwrap_or(u8::MAX))
}

fn expected_absence(observed: &[HolderPresence]) -> Option<f64> {
    let gone_now = observed.last() == Some(&HolderPresence::Gone);
    let since = gone_since(observed).filter(|_| gone_now)?;
    Some(seconds(observed.len() - 1) - seconds(since))
}

proptest! {
    #[test]
    fn absence_counts_from_the_first_gone_sighting_since_the_holder_was_last_seen(
        observed in presences(),
    ) {
        let mut absence = HolderAbsence::default();
        for (index, presence) in observed.iter().enumerate() {
            let reported = absence.observe(*presence, seconds(index));
            prop_assert_eq!(reported, expected_absence(&observed[..=index]));
        }
    }
}
