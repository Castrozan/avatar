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
    (0..SERVANTS.len(), any::<bool>()).prop_map(|(index, focused)| LivePane {
        pane_id: String::new(),
        servant: Some(SERVANTS[index].to_owned()),
        focused,
    })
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

fn panes_in_order(panes: &[LivePane], focused: bool) -> Vec<String> {
    let chosen = panes.iter().filter(|pane| pane.focused == focused);
    chosen.map(|pane| pane.pane_id.clone()).collect()
}

proptest! {
    #[test]
    fn focused_panes_lead_and_listing_order_holds_otherwise(
        panes in prop::collection::vec(pane_strategy(), 0..12).prop_map(numbered)
    ) {
        let listed: Vec<String> = live_sessions(&panes).into_iter().map(|session| session.pane).collect();
        let mut expected = panes_in_order(&panes, true);
        expected.extend(panes_in_order(&panes, false));
        prop_assert_eq!(listed, expected);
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
