use serde_json::{Value, json};

fn lacks_output(command: &Value) -> bool {
    command.get("type") == Some(&json!("speak")) && !has_output(command)
}

fn has_output(command: &Value) -> bool {
    command
        .get("output")
        .and_then(Value::as_str)
        .is_some_and(|output| !output.is_empty())
}

#[must_use]
pub fn with_speech_output(command: Value) -> Value {
    if !lacks_output(&command) {
        return command;
    }
    let mut chosen = command;
    chosen["output"] = json!("both");
    chosen
}
