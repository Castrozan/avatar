use std::fs::File;
use std::io::{self, Write};

use super::source::{CaptureLauncher, CaptureStream};

pub trait AudioShelf: Clone {
    fn open(&self, device: &str) -> io::Result<File>;
}

pub struct SavingCapture<Launcher, Shelf> {
    launcher: Launcher,
    shelf: Option<Shelf>,
}

impl<Launcher, Shelf> SavingCapture<Launcher, Shelf> {
    pub const fn new(launcher: Launcher, shelf: Option<Shelf>) -> Self {
        Self { launcher, shelf }
    }
}

enum Saving<Shelf> {
    Awaiting { shelf: Shelf, device: String },
    Writing(File),
    Off,
}

impl<Shelf: AudioShelf> Saving<Shelf> {
    fn save(self, frame: &[u8]) -> Self {
        let file = match self {
            Self::Awaiting { shelf, device } => shelf.open(&device),
            Self::Writing(file) => Ok(file),
            Self::Off => return Self::Off,
        };
        file.and_then(|mut open| open.write_all(frame).map(|()| open))
            .map_or(Self::Off, Self::Writing)
    }
}

pub struct SavingStream<Stream, Shelf> {
    stream: Stream,
    saving: Saving<Shelf>,
}

impl<Stream: CaptureStream, Shelf: AudioShelf> CaptureStream for SavingStream<Stream, Shelf> {
    fn read_frame(&mut self) -> Option<Vec<u8>> {
        let frame = self.stream.read_frame()?;
        let saving = std::mem::replace(&mut self.saving, Saving::Off);
        self.saving = saving.save(&frame);
        Some(frame)
    }

    fn end(&mut self) {
        self.stream.end();
    }
}

impl<Launcher: CaptureLauncher, Shelf: AudioShelf> CaptureLauncher
    for SavingCapture<Launcher, Shelf>
{
    type Stream = SavingStream<Launcher::Stream, Shelf>;

    fn launch(&mut self, device: &str) -> io::Result<Self::Stream> {
        let stream = self.launcher.launch(device)?;
        let saving = self
            .shelf
            .clone()
            .map_or(Saving::Off, |shelf| Saving::Awaiting {
                shelf,
                device: device.to_owned(),
            });
        Ok(SavingStream { stream, saving })
    }
}
