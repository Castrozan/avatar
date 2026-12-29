use std::collections::HashMap;
use std::io::{self, Write};
use std::path::PathBuf;

use avatar_discord::client::speak;
use avatar_floor::addressee::current;
use avatar_floor::quiet::Seat;
use avatar_listening::listener::session::bots_of_directory;

use crate::daemons::discord_voice;
use crate::support::runtime::session_directory;

pub(super) type Voice = Box<dyn Write + Send>;

const NO_CALL: &str = "The Discord bridge is not carrying a call";

fn call_voice(rate: u32, bot: Option<&str>) -> io::Result<Box<dyn Write + Send>> {
    let voice = speak(&discord_voice::socket(), bot, rate);
    let voice = voice.map_err(|failure| io::Error::other(format!("{NO_CALL}: {failure}")))?;
    Ok(Box::new(voice))
}

struct FloorVoice {
    directory: PathBuf,
    rate: u32,
    voices: HashMap<Option<String>, Voice>,
}

impl FloorVoice {
    fn holder_bot(&self) -> Option<String> {
        let holder = current(&self.directory).ok().flatten()?;
        bots_of_directory(&self.directory)
            .remove(&holder.pane)
            .flatten()
    }

    fn voice(&mut self) -> io::Result<&mut Voice> {
        let bot = self.holder_bot();
        if !self.voices.contains_key(&bot) {
            let opened = call_voice(self.rate, bot.as_deref())?;
            self.voices.insert(bot.clone(), opened);
        }
        self.voices
            .get_mut(&bot)
            .ok_or_else(|| io::Error::other(NO_CALL))
    }
}

impl Write for FloorVoice {
    fn write(&mut self, pcm: &[u8]) -> io::Result<usize> {
        self.voice()?.write(pcm)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.voices.values_mut().try_for_each(Write::flush)
    }
}

fn floor_voice(rate: u32) -> io::Result<Voice> {
    let mut voice = FloorVoice {
        directory: session_directory(),
        rate,
        voices: HashMap::new(),
    };
    voice.voice()?;
    Ok(Box::new(voice))
}

pub(super) fn carried_voices(seat: Seat, rate: u32) -> io::Result<Vec<Voice>> {
    match seat {
        Seat::Discord => Ok(vec![floor_voice(rate)?]),
        Seat::Room => Ok(Vec::new()),
    }
}
