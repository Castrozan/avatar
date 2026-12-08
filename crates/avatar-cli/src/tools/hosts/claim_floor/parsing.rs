use avatar_floor::agent_pane::is_a_host_name;
use avatar_floor::floor::RemoteAgent;

const HOST_VARIABLE: &str = "AVATAR_AGENT_HOST";

pub(super) fn parse_remote_agent(text: &str) -> Result<RemoteAgent, String> {
    let (host, pane) = text.split_once(':').unwrap_or((text, ""));
    if !is_a_host_name(host) || pane.is_empty() {
        return Err(format!("{text:?} is not HOST:PANE"));
    }
    let this_machine = std::env::var(HOST_VARIABLE).ok();
    Ok(RemoteAgent {
        pane: pane.to_owned(),
        host: (this_machine.as_deref() != Some(host)).then(|| host.to_owned()),
    })
}
