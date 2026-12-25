use std::sync::mpsc::channel;
use std::time::Duration;

use crate::edges::fake_program::fake_program;
use crate::support::Outcome;
use avatar_listening::listener::capture::{CaptureLauncher, CaptureStream, ProcessCapture};

#[test]
fn a_capture_blocked_on_its_unread_audio_still_ends() -> Outcome {
    let directory = tempfile::tempdir()?;
    let body = "trap '' TERM\nexec cat /dev/zero";
    let program = fake_program(directory.path(), "capture", body)?;
    let mut launcher = ProcessCapture::new(move |_: &str| vec![program.display().to_string()]);
    let mut stream = launcher.launch("headset")?;
    stream.read_frame().ok_or("the capture wrote nothing")?;
    let (ended, ending) = channel();
    std::thread::spawn(move || {
        stream.end();
        ended.send(())
    });
    ending.recv_timeout(Duration::from_secs(10))?;
    Ok(())
}
