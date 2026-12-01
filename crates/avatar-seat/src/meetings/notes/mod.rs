pub mod attribution;
pub mod audience;
pub mod call;
pub mod digest;
pub mod observation;
pub mod ports;
pub mod screen;
pub mod taker;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeakerSource {
    Voice,
    Captions,
}

impl SpeakerSource {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Voice => "voice",
            Self::Captions => "captions",
        }
    }
}
