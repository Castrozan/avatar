use std::io::{self, Write};

use avatar_discord::client::speak;
use avatar_floor::quiet::Seat;

use crate::daemons::discord_voice;

pub(super) type Voice = Box<dyn Write + Send>;

const NO_CALL: &str = "The Discord bridge is not carrying a call";

fn call_voice(rate: u32) -> io::Result<Voice> {
    let voice = speak(&discord_voice::socket(), rate);
    let voice = voice.map_err(|failure| io::Error::other(format!("{NO_CALL}: {failure}")))?;
    Ok(Box::new(voice))
}

pub(super) fn carried_voices(seat: Seat, rate: u32) -> io::Result<Vec<Voice>> {
    match seat {
        Seat::Discord => Ok(vec![call_voice(rate)?]),
        Seat::Room | Seat::Remote => Ok(Vec::new()),
    }
}
