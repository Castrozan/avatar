mod events;
mod queue;
mod speaker;
mod turns;
mod who;

use std::collections::HashMap;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::thread;

use avatar_discord::client;
use avatar_discord::control::{Outcome, Refusal};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

use crate::daemons::listener::transcriber::cloud_transcriber;
use crate::daemons::listener::models::{load_turn_judge, load_voice_activity};
use crate::support::configuration::Configuration;
use crate::support::hex::hex_client;
use events::print;
use queue::Transcription;
use speaker::Speaker;
use turns::Judging;
use who::{Heard, Who};

const TICK_MILLISECONDS: u64 = 20;
const TICK_SILENCE: [u8; 640] = [0; 640];

pub(super) struct HearOptions<'options> {
    pub(super) bot: Option<&'options str>,
    pub(super) with_bots: bool,
    pub(super) language: &'options str,
    pub(super) model: &'options str,
}

struct Ears<'configuration> {
    configuration: &'configuration Configuration,
    speakers: HashMap<String, Speaker>,
    heard: Sender<Heard>,
    clock_ms: u64,
}

pub(super) fn hear(
    socket: &Path,
    options: &HearOptions<'_>,
    configuration: &Configuration,
) -> io::Result<ExitCode> {
    load_voice_activity(configuration)?;
    let judge = load_turn_judge(configuration)?;
    let Ok(stream) = client::hear(socket, options.bot, options.with_bots) else {
        print(&json!(Outcome::refused(Refusal::BridgeNotRunning)));
        return Ok(ExitCode::FAILURE);
    };
    let (heard, judging) = channel();
    let (utterances, transcribing) = channel();
    let judging = thread::spawn(move || Judging::new(judge, utterances).run(&judging));
    let transcription = Transcription {
        cloud: cloud_transcriber(configuration),
        client: hex_client(),
        model: options.model.to_owned(),
        language: options.language.to_owned(),
    };
    let transcribing = thread::spawn(move || transcription.run(&transcribing));
    let mut ears = Ears {
        configuration,
        speakers: HashMap::new(),
        heard,
        clock_ms: 0,
    };
    let code = ears.listen(BufReader::new(stream), options.bot)?;
    ears.finish();
    drop(ears);
    drop(judging.join());
    drop(transcribing.join());
    Ok(code)
}

impl Ears<'_> {
    fn listen(&mut self, stream: impl BufRead, bot: Option<&str>) -> io::Result<ExitCode> {
        for line in stream.lines() {
            let event: Value = serde_json::from_str(&line?).map_err(io::Error::other)?;
            match event.get("event").and_then(Value::as_str) {
                Some("tick") => self.tick(&event),
                Some("left") => self.left(&event),
                Some("joined") => print(&joined(&event)),
                Some("bot_left") => print(&json!({"event": "bot_left", "bot": bot})),
                _ => {
                    print(&event);
                    return Ok(ExitCode::FAILURE);
                }
            }
        }
        Ok(ExitCode::SUCCESS)
    }

    fn tick(&mut self, event: &Value) {
        let voices = event
            .get("voices")
            .and_then(Value::as_array)
            .map_or(&[][..], Vec::as_slice);
        let mut speaking = Vec::new();
        for voice in voices {
            if let Some((who, pcm)) = voice_of(voice) {
                speaking.push(who.user.clone());
                let items = self.speaker(who).hear(&pcm);
                send(&self.heard, items);
            }
        }
        for (user, speaker) in &mut self.speakers {
            if !speaking.contains(user) {
                send(&self.heard, speaker.hear(&TICK_SILENCE));
            }
        }
        self.clock_ms += TICK_MILLISECONDS;
    }

    fn speaker(&mut self, who: Who) -> &mut Speaker {
        let clock_ms = self.clock_ms;
        let configuration = self.configuration;
        let who = Arc::new(who);
        let speaker = self.speakers.entry(who.user.clone()).or_insert_with(|| {
            let activity = load_voice_activity(configuration)
                .unwrap_or_else(|error| panic!("The voice model stopped loading: {error}"));
            Speaker::new(Arc::clone(&who), clock_ms, activity)
        });
        if speaker.who() != &who {
            speaker.rename(who);
        }
        speaker
    }

    fn left(&mut self, event: &Value) {
        let user = event.get("user").and_then(Value::as_str).unwrap_or_default();
        if let Some(mut speaker) = self.speakers.remove(user) {
            send(&self.heard, speaker.finish());
        }
        print(&json!({
            "event": "left",
            "user": event.get("user"),
            "name": event.get("name"),
            "bot": event.get("bot"),
        }));
    }

    fn finish(&mut self) {
        for (_, mut speaker) in self.speakers.drain() {
            send(&self.heard, speaker.finish());
        }
    }
}

fn send(heard: &Sender<Heard>, items: Vec<Heard>) {
    for item in items {
        drop(heard.send(item));
    }
}

fn joined(event: &Value) -> Value {
    json!({
        "event": "joined",
        "user": event.get("user"),
        "name": event.get("name"),
        "bot": event.get("bot"),
    })
}

fn voice_of(voice: &Value) -> Option<(Who, Vec<u8>)> {
    let pcm = STANDARD.decode(voice.get("pcm")?.as_str()?).ok()?;
    let who = Who {
        user: voice.get("user")?.as_str()?.to_owned(),
        name: voice.get("name")?.as_str()?.to_owned(),
        bot: voice.get("bot")?.as_bool()?,
    };
    Some((who, pcm))
}
