use serde_json::{Value, json};

use super::ledger::KEY;
use super::server::Shared;
use super::{fresh, inspect, provisioned_for};
use crate::support::{Outcome, block_on};

fn names(spoken: &[&str]) -> Vec<String> {
    spoken.iter().map(|name| (*name).to_owned()).collect()
}

fn names_taught(ledger: &Shared) -> Value {
    let recognizer = |agent: &Value| agent["conversation_config"]["asr"]["keywords"].clone();
    inspect(ledger, |found| recognizer(&found.agents[0]))
}

#[test]
fn the_recognizer_is_taught_the_names_the_agent_answers_to() -> Outcome {
    let ledger = fresh();
    block_on(provisioned_for(&ledger, KEY, &names(&["Okita"])))??;
    assert_eq!(names_taught(&ledger), json!(["Okita"]));
    Ok(())
}

#[test]
fn another_holder_replaces_the_names_taught_before() -> Outcome {
    let ledger = fresh();
    block_on(provisioned_for(&ledger, KEY, &names(&["Okita"])))??;
    block_on(provisioned_for(&ledger, KEY, &names(&["Altera"])))??;
    assert_eq!(names_taught(&ledger), json!(["Altera"]));
    Ok(())
}

#[test]
fn a_room_without_a_holder_teaches_no_name() -> Outcome {
    let ledger = fresh();
    block_on(provisioned_for(&ledger, KEY, &names(&["Okita"])))??;
    block_on(provisioned_for(&ledger, KEY, &[]))??;
    assert_eq!(names_taught(&ledger), json!([]));
    Ok(())
}
