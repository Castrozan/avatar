use avatar_floor::agent_pane::is_a_host_name;
use avatar_floor::floor::RemoteAgent;

#[derive(Clone)]
pub(super) struct NamedAgent {
    host: String,
    pane: String,
}

impl NamedAgent {
    pub(super) fn seen_from(&self, this_machine: Option<&str>) -> RemoteAgent {
        RemoteAgent {
            pane: self.pane.clone(),
            host: (this_machine != Some(self.host.as_str())).then(|| self.host.clone()),
        }
    }
}

pub(super) fn parse_named_agent(text: &str) -> Result<NamedAgent, String> {
    let (host, pane) = text.split_once(':').unwrap_or((text, ""));
    if !is_a_host_name(host) || pane.is_empty() {
        return Err(format!("{text:?} is not HOST:PANE"));
    }
    Ok(NamedAgent {
        host: host.to_owned(),
        pane: pane.to_owned(),
    })
}
