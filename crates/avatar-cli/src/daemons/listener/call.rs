use std::io::{self, BufRead, BufReader, Lines};
use std::os::unix::net::UnixStream;

use avatar_discord::client;
use avatar_listening::listener::capture::{CallStream, CallVoice, bot_of_device, hearing_device};
use avatar_listening::listener::session::bots_of_directory;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::Value;

use crate::daemons::discord_voice::socket;
use crate::support::runtime::session_directory;

pub(crate) struct DiscordCall {
    lines: Lines<BufReader<UnixStream>>,
}

impl DiscordCall {
    pub(super) fn open(device: &str) -> io::Result<Self> {
        let heard = hearing_device(device, &bots_of_directory(&session_directory()));
        let stream = client::hear(&socket(), bot_of_device(&heard), false)?;
        Ok(Self {
            lines: BufReader::new(stream).lines(),
        })
    }
}

fn voice_of(voice: &Value) -> Option<CallVoice> {
    Some(CallVoice {
        user: voice.get("user")?.as_str()?.to_owned(),
        name: voice.get("name")?.as_str()?.to_owned(),
        pcm: STANDARD.decode(voice.get("pcm")?.as_str()?).ok()?,
    })
}

impl CallStream for DiscordCall {
    fn next_tick(&mut self) -> Option<Vec<CallVoice>> {
        loop {
            let event: Value = serde_json::from_str(&self.lines.next()?.ok()?).ok()?;
            match event.get("event").and_then(Value::as_str) {
                Some("tick") => {
                    let voices = event.get("voices").and_then(Value::as_array);
                    let voices = voices.map_or(&[][..], Vec::as_slice);
                    return Some(voices.iter().filter_map(voice_of).collect());
                }
                Some("joined" | "left") => {}
                _ => return None,
            }
        }
    }
}
