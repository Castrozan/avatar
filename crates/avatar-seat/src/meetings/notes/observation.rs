use serde::Deserialize;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct Caption {
    pub speaker: String,
    pub text: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct PageObservation {
    pub in_call: bool,
    pub muted: Option<bool>,
    pub captions_visible: bool,
    pub captions: Vec<Caption>,
    pub presenter: Option<String>,
    pub screen: Option<Vec<u8>>,
}
