use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Who {
    pub(super) user: String,
    pub(super) name: String,
    pub(super) bot: bool,
}

pub(super) type Person = Arc<Who>;

pub(super) struct Segment {
    pub(super) who: Person,
    pub(super) pcm: Vec<u8>,
    pub(super) start_ms: u64,
    pub(super) end_ms: u64,
}

pub(super) enum Heard {
    Segment(Segment),
    Gone(String),
}

pub(super) struct Utterance {
    pub(super) who: Person,
    pub(super) pcm: Vec<u8>,
    pub(super) start_ms: u64,
    pub(super) end_ms: u64,
}
