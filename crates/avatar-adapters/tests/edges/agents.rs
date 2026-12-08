use avatar_adapters::commands::{AgentDirectory, ListedAgent};

use crate::fakes::{TestResult, Tools};

const LISTING: &str = r#"{
"rexed":{"paneId":"block:01a2","servant":"Ibuki-dōji","sessionId":"s1","transport":"rex"},
"herded":{"paneId":"w4A:p1","servant":"Sasaki Kojirou","transport":"herdr"},
"webhook":{"paneId":"","servant":"Gardas"},
"stray":"text"}"#;

fn agent(pane: &str, servant: &str, session: Option<&str>) -> ListedAgent {
    ListedAgent {
        pane_id: pane.to_owned(),
        servant: Some(servant.to_owned()),
        harness_session: session.map(str::to_owned),
    }
}

fn listed_in_peer_order() -> Vec<ListedAgent> {
    vec![
        agent("w4A:p1", "Sasaki Kojirou", None),
        agent("block:01a2", "Ibuki-dōji", Some("s1")),
    ]
}

#[test]
fn a2a_lists_agents_in_rex_blocks_and_herdr_panes_alike() -> TestResult {
    let body = format!("[ \"$1 $2\" = 'list --json' ] && cat <<'JSON'\n{LISTING}\nJSON");
    let tools = Tools::with(&[("a2a", &body)])?;
    let listed = AgentDirectory::new(tools.programs()).listed_agents();
    assert_eq!(listed, Some(listed_in_peer_order()));
    Ok(())
}

#[test]
fn a_missing_failing_or_garbled_a2a_lists_nothing_known() -> TestResult {
    let tools = Tools::with(&[])?;
    let directory = AgentDirectory::new(tools.programs());
    assert_eq!(directory.listed_agents(), None);
    tools.write("a2a", "echo not-json")?;
    assert_eq!(directory.listed_agents(), None);
    tools.write("a2a", &format!("cat <<'JSON'\n{LISTING}\nJSON\nexit 1"))?;
    assert_eq!(directory.listed_agents(), None);
    Ok(())
}

#[test]
fn a2a_refusing_because_no_agent_is_attached_lists_an_empty_directory() -> TestResult {
    let refusal = "the a2a daemon is running but no pane is hosting an agent right now";
    let tools = Tools::with(&[("a2a", &format!("echo '{refusal}' >&2\nexit 1"))])?;
    let listed = AgentDirectory::new(tools.programs()).listed_agents();
    assert_eq!(listed, Some(Vec::new()));
    Ok(())
}
