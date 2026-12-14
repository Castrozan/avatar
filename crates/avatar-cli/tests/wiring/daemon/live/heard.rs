use serde_json::Value;

pub(super) struct Heard {
    pub(super) api_keys: Vec<String>,
    pub(super) bodies: Vec<Value>,
    pub(super) messages: Vec<Value>,
}

fn prompt_of(message: &Value) -> Value {
    message["conversation_config_override"]["agent"]["prompt"]["prompt"].clone()
}

fn recognizer_names_of(agent: &Value) -> Value {
    agent["conversation_config"]["asr"]["keywords"].clone()
}

impl Heard {
    pub(super) fn recognizer_names(&self) -> Value {
        let mut bodies = self.bodies.iter();
        let agent = bodies.find(|body| body["conversation_config"].is_object());
        agent.map_or(Value::Null, recognizer_names_of)
    }

    pub(super) fn streamed_audio(&self) -> bool {
        self.messages
            .iter()
            .any(|message| message["user_audio_chunk"].is_string())
    }

    pub(super) fn instructions(&self) -> Value {
        let mut messages = self.messages.iter();
        let started =
            messages.find(|message| message["type"] == "conversation_initiation_client_data");
        started.map_or(Value::Null, prompt_of)
    }

    pub(super) fn told(&self, notice: &str) -> bool {
        let text = format!("Agent progress: {notice}");
        let matches =
            |message: &Value| message["type"] == "contextual_update" && message["text"] == text;
        self.messages.iter().any(matches)
    }

    pub(super) fn delivered(&self, answer: &str) -> bool {
        let text = format!("Agent answer: {answer}");
        let matches =
            |message: &Value| message["type"] == "user_message" && message["text"] == text;
        self.messages.iter().any(matches)
    }
}
