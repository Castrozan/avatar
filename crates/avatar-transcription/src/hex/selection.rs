use super::request::{HexModel, installed_model};
use crate::error::Outcome;
use serde::Deserialize;

pub(super) const CONTROL_PATH: &str = "/control";
pub(super) const STATUS_COMMAND: &str = r#"{"version":6,"command":"status"}"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ModelPreference {
    Fastest,
    SelectedInHex,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct SelectedModel {
    pub id: String,
    pub language: Option<String>,
}

#[derive(Deserialize)]
struct HexStatus {
    model: Option<SelectedModel>,
}

#[must_use]
pub fn selected_model_of(status: &[u8]) -> Option<SelectedModel> {
    let status: HexStatus = serde_json::from_slice(status).ok()?;
    status.model
}

pub fn model_and_language<'answer>(
    models: &'answer [HexModel],
    selected: Option<&'answer SelectedModel>,
    language: Option<&'answer str>,
) -> Outcome<(&'answer str, Option<&'answer str>)> {
    let installed = |choice: &&SelectedModel| {
        let id = &choice.id;
        models
            .iter()
            .any(|model| model.installed && &model.id == id)
    };
    selected.filter(installed).map_or_else(
        || Ok((installed_model(models)?, language)),
        |choice| Ok((&choice.id, language.or(choice.language.as_deref()))),
    )
}
