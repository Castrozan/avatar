use super::attention::{Attention, FRAME_BYTES, Ignored, Kept, Notice};
use super::cut::{Cut, CutPart};
use super::hearing::BargeInHearing;
use super::source::FrameSink;
use crate::numeric::count_as_f64;
use crate::speech_segmenter::{FRAME_SECONDS, SpeechSegmenter};
use crate::turn_detector::{TurnFinishedJudge, TurnTracker};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeardMoments {
    pub speech_ended: f64,
    pub segment_closed: f64,
}

pub trait SegmentDesk {
    fn begin_pending(&mut self);
    fn finish_pending(&mut self);
    fn enqueue(
        &mut self,
        source: &str,
        segment: Vec<u8>,
        turn_finished: bool,
        heard: HeardMoments,
    ) -> bool;
    fn cut(&mut self, source: &str, cut: Cut);
}

pub struct SourceSpeech<Judge, Hearing, Listening, Desk> {
    source: String,
    segmenter: SpeechSegmenter,
    turn: TurnTracker<Judge>,
    hearing: Hearing,
    attention: Listening,
    desk: Desk,
    is_pending: bool,
    now: fn() -> f64,
}

impl<Judge, Hearing, Listening, Desk> SourceSpeech<Judge, Hearing, Listening, Desk>
where
    Judge: TurnFinishedJudge,
    Hearing: BargeInHearing,
    Listening: Attention,
    Desk: SegmentDesk,
{
    pub fn new(
        source: &str,
        (judge, hearing, attention): (Judge, Hearing, Listening),
        desk: Desk,
        now: fn() -> f64,
    ) -> Self {
        Self {
            source: source.to_owned(),
            segmenter: SpeechSegmenter::default(),
            turn: TurnTracker::new(judge),
            hearing,
            attention,
            desk,
            is_pending: false,
            now,
        }
    }

    pub fn feed(&mut self, frame: &[u8]) {
        let was_active = self.segmenter.active();
        if !was_active {
            self.segmenter.hear_from(self.attention.quietest_level());
        }
        let segment = self.segmenter.feed(frame.to_vec());
        (self.segmenter.active() && !was_active).then(|| self.begin_segment());
        let notice = self.attention.hear(&self.segmenter);
        let trusted = self.segmenter.loud() && self.attention.trusts_the_voice();
        self.hearing.hear(frame, trusted);
        if was_active && !self.segmenter.active() {
            self.hand_over(segment);
        } else {
            self.follow_the_voice(notice);
        }
    }

    fn begin_segment(&mut self) {
        self.hold_the_turn();
        self.attention.begin_segment();
        self.hearing.begin_segment();
    }

    fn hold_the_turn(&mut self) {
        (!self.is_pending).then(|| self.desk.begin_pending());
        self.is_pending = true;
    }

    fn release_the_turn(&mut self) {
        self.is_pending.then(|| self.desk.finish_pending());
        self.is_pending = false;
    }

    fn follow_the_voice(&mut self, notice: Notice) {
        match notice {
            Notice::Nothing => {}
            Notice::Stranger => self.release_the_turn(),
            Notice::Known => self.hold_the_turn(),
            Notice::KnownGone => self.flush(),
        }
    }

    fn hand_over(&mut self, segment: Option<Vec<u8>>) {
        match segment.map(|segment| self.attention.kept(segment)) {
            Some(Ok(kept)) => self.enqueue_segment(kept),
            Some(Err(ignored)) => {
                self.release_the_turn();
                self.report_ignored(ignored);
            }
            None => self.release_the_turn(),
        }
    }

    fn report_ignored(&mut self, ignored: Ignored) {
        let seconds = count_as_f64(ignored.frames) * FRAME_SECONDS;
        let cut = Cut {
            part: CutPart::Whole,
            started_at: (self.now)() - seconds,
            seconds,
            closest: ignored.closest,
            needed: Some(ignored.needed),
        };
        self.desk.cut(&self.source, cut);
    }

    fn report_trimmed(&mut self, kept: &Kept, closed: f64) {
        let before = count_as_f64(kept.frames_before_speech) * FRAME_SECONDS;
        let after = count_as_f64(kept.frames_after_speech) * FRAME_SECONDS;
        let spoken = count_as_f64(kept.audio.len().div_ceil(FRAME_BYTES)) * FRAME_SECONDS;
        let parts = [
            (CutPart::Start, closed - after - spoken - before, before),
            (CutPart::End, closed - after, after),
        ];
        for (part, started_at, seconds) in parts {
            if seconds > 0.0 {
                let cut = Cut {
                    part,
                    started_at,
                    seconds,
                    closest: None,
                    needed: None,
                };
                self.desk.cut(&self.source, cut);
            }
        }
    }

    fn enqueue_segment(&mut self, kept: Kept) {
        self.hold_the_turn();
        let closed = (self.now)();
        self.report_trimmed(&kept, closed);
        let strangers_since = count_as_f64(kept.frames_after_speech) * FRAME_SECONDS;
        let heard = HeardMoments {
            speech_ended: closed
                - self
                    .segmenter
                    .closing_silence_seconds()
                    .max(strangers_since),
            segment_closed: closed,
        };
        let finished = self.turn.add(&kept.audio);
        let accepted = self.desk.enqueue(&self.source, kept.audio, finished, heard);
        if accepted {
            self.is_pending = false;
        } else {
            self.release_the_turn();
        }
    }

    pub fn flush(&mut self) {
        let was_active = self.segmenter.active();
        let segment = self.segmenter.flush();
        was_active.then(|| self.hand_over(segment));
    }
}

impl<Judge, Hearing, Listening, Desk> FrameSink for SourceSpeech<Judge, Hearing, Listening, Desk>
where
    Judge: TurnFinishedJudge,
    Hearing: BargeInHearing,
    Listening: Attention,
    Desk: SegmentDesk,
{
    fn feed(&mut self, frame: &[u8]) {
        SourceSpeech::feed(self, frame);
    }

    fn flush(&mut self) {
        SourceSpeech::flush(self);
    }
}
