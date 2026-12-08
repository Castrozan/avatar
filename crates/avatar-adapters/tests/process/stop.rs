use std::error::Error;
use std::fs;
use std::path::Path;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use avatar_adapters::microphone::ParecMicrophone;
use avatar_wake::listener::Microphone;
use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;

const CAPTURE_DEAF_TO_TERMINATE: &str = "echo $$ > \"$0.pid\"; trap '' TERM; exec cat /dev/zero";
const STOP_BOUND: Duration = Duration::from_secs(5);

fn stop_within_the_bound(mut microphone: ParecMicrophone) -> Result<(), RecvTimeoutError> {
    let (stopped, waiting) = mpsc::channel();
    thread::spawn(move || {
        microphone.stop();
        let _ = stopped.send(());
    });
    waiting.recv_timeout(STOP_BOUND)
}

fn kill_leftover_capture(program: &Path) -> Result<(), Box<dyn Error>> {
    let recorded = fs::read_to_string(program.with_extension("pid"))?;
    let _ = kill(Pid::from_raw(recorded.trim().parse()?), Signal::SIGKILL);
    Ok(())
}

#[test]
fn stop_ends_a_capture_writing_into_a_full_pipe_that_never_sees_the_terminate_signal()
-> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let program = super::script(directory.path(), "capture", CAPTURE_DEAF_TO_TERMINATE)?;
    let mut microphone = ParecMicrophone::new(&program);
    microphone.start();
    assert_eq!(microphone.next_frame().map(|frame| frame.len()), Some(1024));
    let stopped = stop_within_the_bound(microphone);
    kill_leftover_capture(&program)?;
    assert_eq!(stopped, Ok(()));
    Ok(())
}
