use avatar_floor::addressee::{ADDRESSEE_FILE, Addressee, holder_other_than as other_holder};

use crate::talk::failure::TalkFailure;
use crate::talk::ports::Files;

pub fn current(files: &mut impl Files) -> Result<Option<Addressee>, TalkFailure> {
    let Some(text) = files.read(ADDRESSEE_FILE) else {
        return Ok(None);
    };
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|error| invalid(&error.to_string()))
}

fn invalid(detail: &str) -> TalkFailure {
    TalkFailure::new(format!("The addressee record is invalid: {detail}"))
}

pub fn holder_other_than(
    files: &mut impl Files,
    pane: Option<&str>,
) -> Result<Option<Addressee>, TalkFailure> {
    let holder = current(files)?;
    let other = other_holder(holder.as_ref(), pane);
    Ok(other.cloned())
}

pub fn addresses(files: &mut impl Files, pane: Option<&str>) -> Result<bool, TalkFailure> {
    let holder = current(files)?;
    Ok(other_holder(holder.as_ref(), pane).is_none())
}
