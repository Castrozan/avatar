use avatar_routing::hearing::spoken_name_index::sessions_by_spoken_name;
use avatar_routing::names::session::Session;
use avatar_routing::names::spoken_names::answered_names;
use avatar_routing::text::folding::folded;
use proptest::prelude::*;

const SERVANTS: [&str; 5] = [
    "Tamamo Cat",
    "Tamamo-no-Mae",
    "Quetzalcoatl",
    "Katsushika",
    "Ishtar",
];

fn session_strategy() -> impl Strategy<Value = Session> {
    (0..SERVANTS.len(), "[a-z:0-9]{1,4}").prop_map(|(index, pane)| Session {
        servant: SERVANTS[index].to_owned(),
        pane,
        host: None,
    })
}

fn answers_to(session: &Session, name: &str) -> bool {
    let answered = answered_names(&session.servant);
    answered.iter().any(|spoken| folded(spoken) == name)
}

proptest! {
    #[test]
    fn each_spoken_name_reaches_the_first_listed_session_answering_to_it(
        sessions in prop::collection::vec(session_strategy(), 0..12)
    ) {
        let index = sessions_by_spoken_name(&sessions);
        for session in &sessions {
            for spoken in answered_names(&session.servant) {
                let name = folded(&spoken);
                let first = sessions.iter().find(|candidate| answers_to(candidate, &name));
                let reached: Vec<&Session> = index
                    .iter()
                    .filter(|(known, _)| *known == name)
                    .map(|(_, found)| found)
                    .collect();
                prop_assert_eq!(reached, first.into_iter().collect::<Vec<_>>());
            }
        }
    }
}
