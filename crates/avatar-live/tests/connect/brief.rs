use std::error::Error;
use std::net::SocketAddr;

use avatar_live::client::{LiveClient, SessionRequest};
use avatar_live::session::{Situation, initiation, instructions};
use proptest::prelude::*;
use serde_json::{Value, json};

use super::request_for;
use super::server::start;
use crate::support::{Outcome, block_on};

const HEADER: &str = "What the agent holding the floor is working on:";
const BRIEF: &str = "Fixing the flaky nightly build; retrying twice was just decided.";

fn situation() -> impl Strategy<Value = Situation<'static>> {
    (any::<bool>(), any::<bool>()).prop_map(|(taking_over, in_a_call)| Situation {
        taking_over,
        in_a_call,
        brief: None,
    })
}

fn briefed<'brief>(situation: Situation<'_>, brief: &'brief str) -> Situation<'brief> {
    Situation {
        taking_over: situation.taking_over,
        in_a_call: situation.in_a_call,
        brief: Some(brief),
    }
}

proptest! {
    #[test]
    fn a_brief_follows_the_fixed_instructions_verbatim_under_its_header(
        unbriefed in situation(),
        brief in "\\PC{1,120}".prop_filter("not blank", |text| !text.trim().is_empty())
    ) {
        let fixed = instructions(unbriefed);
        prop_assert_eq!(
            instructions(briefed(unbriefed, &brief)),
            format!("{fixed}\n\n{HEADER}\n{brief}")
        );
    }

    #[test]
    fn a_blank_brief_leaves_the_instructions_unchanged(
        unbriefed in situation(), blank in "[ \t\r\n]{0,6}"
    ) {
        prop_assert_eq!(instructions(briefed(unbriefed, &blank)), instructions(unbriefed));
    }
}

#[test]
fn the_initiation_message_carries_the_brief_in_its_prompt_override() {
    let with_brief = briefed(Situation::default(), BRIEF);
    let message = initiation("v", with_brief);
    assert_eq!(
        message["conversation_config_override"]["agent"]["prompt"]["prompt"],
        json!(instructions(with_brief))
    );
}

async fn connect_in(address: SocketAddr, situation: Situation<'_>) -> Outcome {
    let url = format!("ws://{address}/");
    let unbriefed = request_for(&url, "v", false);
    let request = SessionRequest {
        situation,
        ..unbriefed
    };
    LiveClient::connect(&request).await?;
    Ok(())
}

async fn instructions_sent(situation: Situation<'_>) -> Result<Value, Box<dyn Error>> {
    let started = json!({"type": "conversation_initiation_metadata"});
    let mut server = start(&[started]).await?;
    connect_in(server.address, situation).await?;
    let initiation = server.received.recv().await.unwrap_or_default();
    Ok(initiation["conversation_config_override"]["agent"]["prompt"]["prompt"].clone())
}

#[test]
fn the_handshake_sends_the_brief_to_the_live_provider() -> Outcome {
    let briefed = briefed(Situation::default(), BRIEF);
    let with_brief = block_on(instructions_sent(briefed))??;
    let without_brief = block_on(instructions_sent(Situation::default()))??;
    assert_eq!(with_brief, json!(instructions(briefed)));
    assert_eq!(without_brief, json!(instructions(Situation::default())));
    Ok(())
}
