use avatar_listening::barge_in::decision::{SPEECH_FRAMES, SPEECH_PROBABILITY};
use std::time::Duration;

use avatar_listening::pcm::frame_level;
use avatar_listening::speech_segmenter::{SPEECH_LEVEL, SpeechSegmenter};
use serde_json::json;

use super::events::print;
use super::who::{Heard, Person, Segment};
use crate::support::configuration::ScoredVoice;

const CALL_TRAILING_SILENCE_FRAMES: usize = 12;

const FRAME_MILLISECONDS: u64 = 32;
const FRAME_SAMPLES: usize = 512;
const BYTES_PER_SAMPLE: usize = 2;
const FRAME_BYTES: usize = FRAME_SAMPLES * BYTES_PER_SAMPLE;

pub(super) struct Speaker {
    who: Person,
    origin_ms: u64,
    buffer: Vec<u8>,
    frames: u64,
    segmenter: SpeechSegmenter,
    activity: ScoredVoice,
    activity_dirty: bool,
    streak: usize,
    announced: bool,
}

impl Speaker {
    pub(super) fn new(who: Person, origin_ms: u64, activity: ScoredVoice) -> Self {
        Self {
            who,
            origin_ms,
            buffer: Vec::new(),
            frames: 0,
            segmenter: SpeechSegmenter::closing_after(CALL_TRAILING_SILENCE_FRAMES),
            activity,
            activity_dirty: false,
            streak: 0,
            announced: false,
        }
    }

    pub(super) fn who(&self) -> &Person {
        &self.who
    }

    pub(super) fn rename(&mut self, who: Person) {
        self.who = who;
    }

    pub(super) fn hear(&mut self, pcm: &[u8]) -> Vec<Heard> {
        self.buffer.extend_from_slice(pcm);
        let mut heard = Vec::new();
        while self.buffer.len() >= FRAME_BYTES {
            let frame: Vec<u8> = self.buffer.drain(..FRAME_BYTES).collect();
            heard.extend(self.step(frame));
        }
        heard
    }

    pub(super) fn finish(&mut self) -> Vec<Heard> {
        let mut heard = Vec::new();
        if let Some(segment) = self.segmenter.flush() {
            heard.push(self.segment_of(segment));
        }
        heard.push(Heard::Gone(self.who.user.clone()));
        heard
    }

    fn step(&mut self, frame: Vec<u8>) -> Option<Heard> {
        let speech = self.speech_in(&frame);
        self.streak = if speech { self.streak + 1 } else { 0 };
        if self.streak >= SPEECH_FRAMES && !self.announced {
            self.announced = true;
            self.announce();
        }
        let ended = self.segmenter.feed(frame);
        self.frames += 1;
        if self.streak == 0 && !self.segmenter.active() {
            self.announced = false;
        }
        ended.map(|segment| self.segment_of(segment))
    }

    fn speech_in(&mut self, frame: &[u8]) -> bool {
        if frame_level(frame) >= SPEECH_LEVEL {
            self.activity_dirty = true;
            return self.activity.speech_probability(frame) >= SPEECH_PROBABILITY;
        }
        if self.activity_dirty && !self.segmenter.active() {
            self.activity.reset();
            self.activity_dirty = false;
        }
        false
    }

    fn announce(&self) {
        let streak_frames = u64::try_from(SPEECH_FRAMES).unwrap_or_default();
        let first = self.frames.saturating_sub(streak_frames.saturating_sub(1));
        print(&json!({
            "event": "speech_started",
            "user": self.who.user,
            "name": self.who.name,
            "at_ms": self.origin_ms + first * FRAME_MILLISECONDS,
        }));
    }

    fn segment_of(&self, segment: Vec<u8>) -> Heard {
        let frames = u64::try_from(segment.len() / FRAME_BYTES).unwrap_or_default();
        let closed_ms = self.origin_ms + self.frames * FRAME_MILLISECONDS;
        let start_ms = closed_ms.saturating_sub(frames * FRAME_MILLISECONDS);
        let silence = Duration::from_secs_f64(self.segmenter.closing_silence_seconds().max(0.0));
        let silence_ms = u64::try_from(silence.as_millis()).unwrap_or_default();
        let end_ms = closed_ms.saturating_sub(silence_ms);
        Heard::Segment(Segment {
            who: self.who.clone(),
            pcm: segment,
            start_ms,
            end_ms,
        })
    }
}
