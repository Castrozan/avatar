#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeakerSource {
    Voice,
    Captions,
    CaptionsByVoice,
    VoiceLabel,
}

impl SpeakerSource {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Voice => "voice",
            Self::Captions => "captions",
            Self::CaptionsByVoice => "captions_by_voice",
            Self::VoiceLabel => "voice_label",
        }
    }

    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        [
            Self::Voice,
            Self::Captions,
            Self::CaptionsByVoice,
            Self::VoiceLabel,
        ]
        .into_iter()
        .find(|source| source.name() == name)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Line {
    pub id: i64,
    pub started_at: f64,
    pub ended_at: f64,
    pub source: String,
    pub text: String,
    pub speaker: Option<String>,
    pub speaker_source: Option<SpeakerSource>,
    pub audience: Option<String>,
    pub meeting: Option<i64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Meeting {
    pub id: i64,
    pub started_at: f64,
    pub heard_until: f64,
    pub title: Option<String>,
    pub application: Option<String>,
}
