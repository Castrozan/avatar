use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "request", rename_all = "snake_case")]
pub enum Request {
    Act {
        game: Option<String>,
        name: String,
        data: Option<String>,
        wait: f64,
    },
    Next {
        wait: f64,
    },
    Status,
    Spoken,
    Close,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Answer {
    pub done: bool,
    pub text: String,
}

impl Answer {
    pub(crate) fn done(text: impl Into<String>) -> Self {
        Self {
            done: true,
            text: text.into(),
        }
    }

    pub(crate) fn refused(text: impl Into<String>) -> Self {
        Self {
            done: false,
            text: text.into(),
        }
    }
}
