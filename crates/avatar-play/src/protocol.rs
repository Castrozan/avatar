use serde::Deserialize;
use serde_json::{Value, json};

const CHARACTER_IDENTIFIER: &str = "neuro";
const WITHOUT_DATA: [&str; 2] = ["startup", "speech/ended"];

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub(crate) struct Action {
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) description: String,
    #[serde(default)]
    pub(crate) schema: Option<Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Force {
    #[serde(default)]
    pub(crate) state: Option<String>,
    pub(crate) query: String,
    #[serde(default)]
    pub(crate) silent: bool,
    pub(crate) action_names: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Outcome {
    pub(crate) id: String,
    pub(crate) success: bool,
    #[serde(default)]
    pub(crate) message: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Line {
    #[serde(default)]
    pub(crate) speaker: String,
    #[serde(default)]
    pub(crate) text: Option<String>,
    #[serde(default)]
    pub(crate) reply: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "command", content = "data")]
pub(crate) enum Said {
    #[serde(rename = "startup")]
    Startup,
    #[serde(rename = "context")]
    Context {
        message: String,
        #[serde(default)]
        silent: bool,
    },
    #[serde(rename = "actions/register")]
    Register { actions: Vec<Action> },
    #[serde(rename = "actions/unregister")]
    Unregister { action_names: Vec<String> },
    #[serde(rename = "actions/force")]
    Force(Force),
    #[serde(rename = "action/result")]
    Result(Outcome),
    #[serde(rename = "speech/started")]
    SpeechStarted(Line),
    #[serde(rename = "speech/ended")]
    SpeechEnded,
}

#[derive(Debug, Deserialize)]
struct Envelope {
    #[serde(default)]
    game: String,
}

pub(crate) fn read(text: &str) -> Option<(String, Said)> {
    let mut value: Value = serde_json::from_str(text).ok()?;
    if WITHOUT_DATA.contains(&value["command"].as_str()?) {
        value.as_object_mut()?.remove("data");
    }
    let envelope: Envelope = serde_json::from_value(value.clone()).ok()?;
    let said = serde_json::from_value(value).ok()?;
    Some((envelope.game, said))
}

pub(crate) fn startup(session: &str, display_name: &str) -> String {
    json!({
        "command": "startup",
        "data": {"session": {
            "sessionId": session,
            "characterId": CHARACTER_IDENTIFIER,
            "displayName": display_name,
        }},
    })
    .to_string()
}

pub(crate) fn action(identifier: &str, name: &str, data: Option<&str>) -> String {
    let mut fields = json!({"id": identifier, "name": name});
    if let Some(data) = data {
        fields["data"] = Value::from(data);
    }
    json!({"command": "action", "data": fields}).to_string()
}

pub(crate) fn speech_finished() -> String {
    json!({"command": "speech_finished", "data": {"isFinal": true}}).to_string()
}
