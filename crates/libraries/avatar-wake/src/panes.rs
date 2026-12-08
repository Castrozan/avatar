use avatar_routing::names::session::Session;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LivePane {
    pub pane_id: String,
    pub servant: Option<String>,
    pub harness_session: Option<String>,
    pub focused: bool,
}

#[must_use]
pub fn live_sessions(panes: &[LivePane]) -> Vec<Session> {
    let focused = panes.iter().filter(|pane| pane.focused);
    let unfocused = panes.iter().filter(|pane| !pane.focused);
    focused
        .chain(unfocused)
        .fold(Vec::new(), first_pane_of_each_session)
        .into_iter()
        .filter_map(live_session)
        .collect()
}

fn first_pane_of_each_session<'pane>(
    mut kept: Vec<&'pane LivePane>,
    pane: &'pane LivePane,
) -> Vec<&'pane LivePane> {
    let session = pane.harness_session.as_ref();
    let repeated = session.is_some_and(|session| {
        kept.iter()
            .any(|earlier| earlier.harness_session.as_ref() == Some(session))
    });
    if !repeated {
        kept.push(pane);
    }
    kept
}

fn live_session(pane: &LivePane) -> Option<Session> {
    let servant = pane.servant.as_deref().filter(|name| !name.is_empty())?;
    Some(Session {
        servant: servant.to_owned(),
        pane: pane.pane_id.clone(),
        host: None,
    })
}
