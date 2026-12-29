use std::io::{self, BufRead, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use super::connection::{connect, send};
use super::pace::Pace;
use crate::control::{Command, Outcome, Refusal, Request};
use crate::mixing::PCM_SAMPLE_BYTES;

const NANOSECONDS_PER_SECOND: u64 = 1_000_000_000;

pub struct CallVoice {
    stream: UnixStream,
    pace: Pace,
    bytes_per_second: u64,
}

pub fn speak(socket: &Path, bot: Option<&str>, rate: u32) -> io::Result<CallVoice> {
    let mut stream = connect(socket)?;
    send(&mut stream, &Request::to(bot, Command::Stream { rate }))?;
    let sample_bytes = u64::try_from(PCM_SAMPLE_BYTES).unwrap_or_default();
    Ok(CallVoice {
        stream,
        pace: Pace::default(),
        bytes_per_second: u64::from(rate) * sample_bytes,
    })
}

fn answered(stream: UnixStream) -> io::Result<Outcome> {
    stream.shutdown(Shutdown::Write)?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line)?;
    Ok(serde_json::from_str(&line)?)
}

impl CallVoice {
    fn length_of(&self, bytes: usize) -> Duration {
        let bytes = u64::try_from(bytes).unwrap_or(u64::MAX);
        let nanoseconds = bytes.saturating_mul(NANOSECONDS_PER_SECOND);
        Duration::from_nanos(
            nanoseconds
                .checked_div(self.bytes_per_second)
                .unwrap_or_default(),
        )
    }

    #[must_use]
    pub fn finish(self) -> Outcome {
        answered(self.stream).unwrap_or(Outcome::refused(Refusal::BridgeClosedTheConnection))
    }
}

impl Write for CallVoice {
    fn write(&mut self, pcm: &[u8]) -> io::Result<usize> {
        let length = self.length_of(pcm.len());
        thread::sleep(self.pace.admit(Instant::now(), length));
        self.stream.write_all(pcm)?;
        Ok(pcm.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}
