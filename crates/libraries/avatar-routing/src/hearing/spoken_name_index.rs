use crate::hearing::wake_windows::push_distinct;
use crate::names::session::Session;
use crate::names::spoken_names::answered_names;
use crate::text::folding::folded;

#[must_use]
pub fn sessions_by_spoken_name(sessions: &[Session]) -> Vec<(String, Session)> {
    sessions
        .iter()
        .flat_map(|session| {
            spoken_names_of(&session.servant)
                .into_iter()
                .map(move |name| (name, session))
        })
        .fold(Vec::new(), keep_the_first_listed)
}

fn keep_the_first_listed(
    mut named: Vec<(String, Session)>,
    (name, session): (String, &Session),
) -> Vec<(String, Session)> {
    if named.iter().all(|(known, _)| *known != name) {
        named.push((name, session.clone()));
    }
    named
}

fn spoken_names_of(servant: &str) -> Vec<String> {
    answered_names(servant)
        .iter()
        .map(|name| folded(name))
        .fold(Vec::new(), push_distinct)
}
