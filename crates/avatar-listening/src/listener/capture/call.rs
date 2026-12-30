use std::collections::HashMap;

use super::attention::FRAME_BYTES;
use super::source::FrameSink;
use super::stop_flag::Stopping;

const TICK_BYTES: usize = 640;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallVoice {
    pub user: String,
    pub name: String,
    pub pcm: Vec<u8>,
}

pub trait CallStream {
    fn next_tick(&mut self) -> Option<Vec<CallVoice>>;
}

struct Caller<Sink> {
    sink: Sink,
    waiting: Vec<u8>,
}

impl<Sink: FrameSink> Caller<Sink> {
    fn new(sink: Sink) -> Self {
        Self {
            sink,
            waiting: Vec::new(),
        }
    }

    fn hear(&mut self, pcm: &[u8]) {
        self.waiting.extend_from_slice(pcm);
        while self.waiting.len() >= FRAME_BYTES {
            let frame: Vec<u8> = self.waiting.drain(..FRAME_BYTES).collect();
            self.sink.feed(&frame);
        }
    }
}

pub fn follow_call<Sink: FrameSink>(
    call: &mut impl CallStream,
    stopping: &impl Stopping,
    mut new_sink: impl FnMut(&CallVoice) -> Sink,
) {
    let mut callers: HashMap<String, Caller<Sink>> = HashMap::new();
    while !stopping.is_set() {
        let Some(voices) = call.next_tick() else {
            break;
        };
        for voice in &voices {
            callers
                .entry(voice.user.clone())
                .or_insert_with(|| Caller::new(new_sink(voice)))
                .hear(&voice.pcm);
        }
        for (user, caller) in &mut callers {
            if !voices.iter().any(|voice| voice.user == *user) {
                caller.hear(&[0; TICK_BYTES]);
            }
        }
    }
    for caller in callers.values_mut() {
        caller.sink.flush();
    }
}
