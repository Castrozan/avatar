use crate::speech_segmenter::{SPEECH_LEVEL, SpeechSegmenter};

pub const FRAME_BYTES: usize = 1024;
pub const KNOWN_SIMILARITY: f64 = 0.4;
const STRANGER_SHARE: f64 = 0.625;
const WINDOW_FRAMES: usize = 47;
const FIRST_LOOK_FRAMES: usize = 31;
const LOOK_EVERY_FRAMES: usize = 8;
const LOOKS_BEFORE_GONE: usize = 3;
const STRANGER_MEMORY_FRAMES: usize = 625;

pub trait VoiceMatch {
    fn similarity(&mut self, audio: &[u8]) -> Option<f64>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    Nothing,
    Stranger,
    Known,
    KnownGone,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Kept {
    pub audio: Vec<u8>,
    pub frames_before_speech: usize,
    pub frames_after_speech: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ignored {
    pub frames: usize,
    pub closest: Option<f64>,
    pub needed: f64,
}

pub trait Attention {
    fn quietest_level(&mut self) -> f64 {
        SPEECH_LEVEL
    }

    fn begin_segment(&mut self);
    fn hear(&mut self, segment: &SpeechSegmenter) -> Notice;
    fn trusts_the_voice(&self) -> bool;
    fn kept(&mut self, segment: Vec<u8>) -> Result<Kept, Ignored>;
}

impl Attention for Box<dyn Attention> {
    fn quietest_level(&mut self) -> f64 {
        (**self).quietest_level()
    }

    fn begin_segment(&mut self) {
        (**self).begin_segment();
    }

    fn hear(&mut self, segment: &SpeechSegmenter) -> Notice {
        (**self).hear(segment)
    }

    fn trusts_the_voice(&self) -> bool {
        (**self).trusts_the_voice()
    }

    fn kept(&mut self, segment: Vec<u8>) -> Result<Kept, Ignored> {
        (**self).kept(segment)
    }
}

pub struct EveryVoice;

impl Attention for EveryVoice {
    fn begin_segment(&mut self) {}

    fn hear(&mut self, _segment: &SpeechSegmenter) -> Notice {
        Notice::Nothing
    }

    fn trusts_the_voice(&self) -> bool {
        true
    }

    fn kept(&mut self, segment: Vec<u8>) -> Result<Kept, Ignored> {
        Ok(Kept {
            audio: segment,
            frames_before_speech: 0,
            frames_after_speech: 0,
        })
    }
}

#[derive(Debug, Default)]
struct Looks {
    next: usize,
    known_from: Option<usize>,
    known_until: usize,
    strangers_since_known: usize,
    strangers: usize,
    closest: Option<f64>,
}

pub struct KnownVoices<Voice> {
    voice: Voice,
    needed: f64,
    looks: Looks,
    frames_since_stranger: Option<usize>,
}

impl<Voice: VoiceMatch> KnownVoices<Voice> {
    #[must_use]
    pub fn new(voice: Voice, needed: f64) -> Self {
        Self {
            voice,
            needed,
            looks: Looks::default(),
            frames_since_stranger: None,
        }
    }

    fn stranger_is_around(&self) -> bool {
        self.frames_since_stranger
            .is_some_and(|frames| frames < STRANGER_MEMORY_FRAMES)
    }

    fn note_known(&mut self, frames: usize) -> Notice {
        let looks = &mut self.looks;
        looks.known_until = frames;
        looks.strangers_since_known = 0;
        if looks.known_from.is_some() {
            return Notice::Nothing;
        }
        looks.known_from = Some(frames.saturating_sub(WINDOW_FRAMES));
        Notice::Known
    }

    fn note_stranger(&mut self) -> Notice {
        self.frames_since_stranger = Some(0);
        self.looks.strangers += 1;
        if self.looks.known_from.is_none() {
            return Notice::Stranger;
        }
        self.looks.strangers_since_known += 1;
        if self.looks.strangers_since_known < LOOKS_BEFORE_GONE {
            return Notice::Nothing;
        }
        Notice::KnownGone
    }

    fn known_part(&self, segment: Vec<u8>, from: usize) -> Kept {
        let frames = segment.len().div_ceil(FRAME_BYTES);
        let until = if self.looks.strangers_since_known > 0 {
            (self.looks.known_until + LOOK_EVERY_FRAMES).min(frames)
        } else {
            frames
        };
        let bytes = from * FRAME_BYTES..(until * FRAME_BYTES).min(segment.len());
        Kept {
            audio: segment[bytes].to_vec(),
            frames_before_speech: from,
            frames_after_speech: frames - until,
        }
    }

    fn surviving_trim(&mut self, part: Kept) -> Result<Kept, Ignored> {
        if part.frames_before_speech + part.frames_after_speech < WINDOW_FRAMES {
            return Ok(part);
        }
        match self.voice.similarity(&part.audio) {
            Some(similarity) if similarity < self.needed => {
                self.note_stranger();
                Err(Ignored {
                    frames: part.audio.len().div_ceil(FRAME_BYTES)
                        + part.frames_before_speech
                        + part.frames_after_speech,
                    closest: Some(similarity),
                    needed: self.needed,
                })
            }
            _ => Ok(part),
        }
    }

    fn accepts_whole(&mut self, segment: &[u8]) -> bool {
        if self.looks.strangers > 0 {
            return false;
        }
        let Some(similarity) = self.similarity(segment) else {
            return true;
        };
        if similarity < self.needed * STRANGER_SHARE {
            self.note_stranger();
            return false;
        }
        similarity >= self.needed || !self.stranger_is_around()
    }

    fn similarity(&mut self, audio: &[u8]) -> Option<f64> {
        let similarity = self.voice.similarity(audio)?;
        let closest = self.looks.closest.unwrap_or(similarity);
        self.looks.closest = Some(closest.max(similarity));
        Some(similarity)
    }
}

impl<Voice> KnownVoices<Voice> {
    pub fn need(&mut self, similarity: f64) {
        self.needed = similarity;
    }
}

impl<Voice: VoiceMatch> Attention for KnownVoices<Voice> {
    fn begin_segment(&mut self) {
        self.looks = Looks {
            next: FIRST_LOOK_FRAMES,
            ..Looks::default()
        };
    }

    fn hear(&mut self, segment: &SpeechSegmenter) -> Notice {
        self.frames_since_stranger = self.frames_since_stranger.map(|frames| frames + 1);
        let frames = segment.frames();
        if frames < self.looks.next || !segment.loud() {
            return Notice::Nothing;
        }
        self.looks.next = frames + LOOK_EVERY_FRAMES;
        match self.similarity(&segment.latest(WINDOW_FRAMES)) {
            Some(similarity) if similarity >= self.needed => self.note_known(frames),
            Some(similarity) if similarity < self.needed * STRANGER_SHARE => self.note_stranger(),
            _ => Notice::Nothing,
        }
    }

    fn trusts_the_voice(&self) -> bool {
        let known = self.looks.known_from.is_some() && self.looks.strangers_since_known == 0;
        known || !self.stranger_is_around()
    }

    fn kept(&mut self, segment: Vec<u8>) -> Result<Kept, Ignored> {
        if let Some(from) = self.looks.known_from {
            let part = self.known_part(segment, from);
            return self.surviving_trim(part);
        }
        if self.accepts_whole(&segment) {
            return Ok(Kept {
                audio: segment,
                frames_before_speech: 0,
                frames_after_speech: 0,
            });
        }
        Err(Ignored {
            frames: segment.len().div_ceil(FRAME_BYTES),
            closest: self.looks.closest,
            needed: self.needed,
        })
    }
}
