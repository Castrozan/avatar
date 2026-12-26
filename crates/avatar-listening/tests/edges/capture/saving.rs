use std::fs::File;
use std::io;
use std::path::PathBuf;

use avatar_listening::listener::capture::{
    AudioShelf, CaptureLauncher, CaptureStream, SavingCapture,
};

use crate::support::Outcome;

struct Frames(Vec<Vec<u8>>);

impl CaptureStream for Frames {
    fn read_frame(&mut self) -> Option<Vec<u8>> {
        self.0.pop()
    }

    fn end(&mut self) {}
}

struct ThreeFrames;

impl CaptureLauncher for ThreeFrames {
    type Stream = Frames;

    fn launch(&mut self, _device: &str) -> io::Result<Frames> {
        Ok(Frames(vec![vec![3; 4], vec![2; 4], vec![1; 4]]))
    }
}

#[derive(Clone)]
struct FileAt(PathBuf);

impl AudioShelf for FileAt {
    fn open(&self, _device: &str) -> io::Result<File> {
        File::create(&self.0)
    }
}

fn heard_while_saving_to(path: PathBuf) -> io::Result<Vec<u8>> {
    let mut stream = SavingCapture::new(ThreeFrames, Some(FileAt(path))).launch("headset")?;
    let heard = std::iter::from_fn(|| stream.read_frame());
    Ok(heard.flatten().collect())
}

#[test]
fn the_saved_sound_is_exactly_what_was_heard() -> Outcome {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("sound");
    let heard = heard_while_saving_to(path.clone())?;
    assert_eq!(heard, [1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3]);
    assert_eq!(std::fs::read(path)?, heard);
    Ok(())
}

#[test]
fn listening_goes_on_when_the_sound_cannot_be_saved() -> Outcome {
    let directory = tempfile::tempdir()?;
    let heard = heard_while_saving_to(directory.path().join("missing/sound"))?;
    assert_eq!(heard.len(), 12);
    Ok(())
}
