use std::io;
use std::path::Path;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use crate::edges::fake_program::fake_program;
use crate::support::Outcome;
use avatar_listening::listener::capture::{CaptureLauncher, CaptureStream, ProcessCapture};

const ENDLESS_AUDIO: &str = "trap '' TERM\nexec cat /dev/zero";

fn endless_capture(directory: &Path) -> io::Result<impl CaptureStream + Send + 'static> {
    let program = fake_program(directory, "capture", ENDLESS_AUDIO)?;
    ProcessCapture::new(move |_: &str| vec![program.display().to_string()]).launch("headset")
}

fn end_in_background(mut stream: impl CaptureStream + Send + 'static) -> Receiver<()> {
    let (ended, ending) = channel();
    std::thread::spawn(move || {
        stream.end();
        ended.send(())
    });
    ending
}

#[test]
fn a_capture_blocked_on_its_unread_audio_still_ends() -> Outcome {
    let directory = tempfile::tempdir()?;
    let mut stream = endless_capture(directory.path())?;
    stream.read_frame().ok_or("the capture wrote nothing")?;
    end_in_background(stream).recv_timeout(Duration::from_secs(10))?;
    Ok(())
}
