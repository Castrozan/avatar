use crate::mixing::Speaker;
use crate::presence::Snowflake;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Hearing {
    pub bots: bool,
    pub separate: bool,
}

#[derive(Debug)]
pub struct HeardVoice {
    pub user: Option<Snowflake>,
    pub speaker: Speaker,
    pub pcm: Vec<i16>,
}

#[derive(Debug, Default)]
pub struct Tick {
    pub voices: Vec<HeardVoice>,
}
