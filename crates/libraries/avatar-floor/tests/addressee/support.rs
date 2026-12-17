use std::error::Error;
use std::path::Path;

use serde_json::Value;

pub(crate) type Outcome = Result<(), Box<dyn Error>>;

pub(crate) fn fixture(relative: &str) -> Result<Value, Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("addressee")
        .join(relative);
    let text = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&text)?)
}

pub(crate) fn rows(value: &Value) -> Result<&[Value], Box<dyn Error>> {
    let array = value.as_array().ok_or("expected a JSON array")?;
    Ok(array.as_slice())
}

pub(crate) fn text(value: &Value) -> Result<&str, Box<dyn Error>> {
    Ok(value.as_str().ok_or("expected a JSON string")?)
}

pub(crate) fn flag(value: &Value) -> Result<bool, Box<dyn Error>> {
    Ok(value.as_bool().ok_or("expected a JSON boolean")?)
}

pub(crate) fn optional_text(value: &Value) -> Result<Option<&str>, Box<dyn Error>> {
    if value.is_null() {
        return Ok(None);
    }
    Ok(Some(text(value)?))
}

pub(crate) fn replay_cases(
    relative: &str,
    key: &str,
    expected: usize,
    replay: fn(&Value) -> Outcome,
) -> Outcome {
    let document = fixture(relative)?;
    let cases = rows(&document[key])?;
    assert_eq!(cases.len(), expected);
    cases.iter().try_for_each(replay)
}
