use serde_json::Value;

use super::BrowserError;

pub(super) fn evaluation_value(answer: &Value) -> Result<Value, BrowserError> {
    match answer.get("exceptionDetails") {
        Some(details) => Err(BrowserError::Protocol {
            message: exception_message(details),
        }),
        None => Ok(answer["result"]["value"].clone()),
    }
}

fn exception_message(details: &Value) -> String {
    details["exception"]["description"]
        .as_str()
        .or_else(|| details["text"].as_str())
        .unwrap_or("page script failed")
        .to_owned()
}
