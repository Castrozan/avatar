use avatar_routing::names::session::Session;
use avatar_routing::names::spoken_names::called_name;
use avatar_wake::addressing::by_called_name;
use avatar_wake::panes::{LivePane, live_sessions};
use proptest::prelude::*;

const SERVANTS: [&str; 5] = ["Voyager", "Medea", "Circe Ninety", "Ibaraki", "Sasaki"];

fn session_strategy() -> impl Strategy<Value = Session> {
    (0..SERVANTS.len(), "[a-z:0-9]{1,4}").prop_map(|(index, pane)| Session {
        servant: SERVANTS[index].to_owned(),
        pane,
        host: None,
    })
}

fn pane_strategy() -> impl Strategy<Value = LivePane> {
    let harness_session = prop::option::of("[ab]");
    (0..SERVANTS.len(), harness_session, any::<bool>()).prop_map(
        |(index, harness_session, focused)| LivePane {
            pane_id: String::new(),
            servant: Some(SERVANTS[index].to_owned()),
            harness_session,
            focused,
        },
    )
}

fn numbered(panes: Vec<LivePane>) -> Vec<LivePane> {
    let numbered = panes.into_iter().enumerate();
    numbered
        .map(|(position, pane)| LivePane {
            pane_id: format!("p{position}"),
            ..pane
        })
        .collect()
}

fn focused_first(panes: &[LivePane]) -> Vec<&LivePane> {
    let focused = panes.iter().filter(|pane| pane.focused);
    focused
        .chain(panes.iter().filter(|pane| !pane.focused))
        .collect()
}

fn shares_a_session(earlier: &[&LivePane], pane: &LivePane) -> bool {
    let session = pane.harness_session.as_ref();
    let same = |other: &&LivePane| other.harness_session.as_ref() == session;
    session.is_some() && earlier.iter().any(same)
}

fn first_pane_of_each_session_focused_first(panes: &[LivePane]) -> Vec<String> {
    let ordered = focused_first(panes);
    let kept = (0..ordered.len())
        .filter(|position| !shares_a_session(&ordered[..*position], ordered[*position]));
    kept.map(|position| ordered[position].pane_id.clone())
        .collect()
}

proptest! {
    #[test]
    fn focused_panes_lead_and_each_harness_session_is_listed_once(
        panes in prop::collection::vec(pane_strategy(), 0..12).prop_map(numbered)
    ) {
        let listed: Vec<String> = live_sessions(&panes).into_iter().map(|session| session.pane).collect();
        prop_assert_eq!(listed, first_pane_of_each_session_focused_first(&panes));
    }

    #[test]
    fn each_called_name_appears_once_and_keeps_the_last_session(
        sessions in prop::collection::vec(session_strategy(), 0..12)
    ) {
        let named = by_called_name(&sessions);
        let mut names: Vec<&String> = named.iter().map(|(name, _)| name).collect();
        names.sort();
        names.dedup();
        prop_assert_eq!(names.len(), named.len());
        for (name, session) in &named {
            let last = sessions.iter().rev().find(|candidate| called_name(&candidate.servant).as_ref() == Some(name));
            prop_assert_eq!(Some(session), last);
        }
    }
}
