use std::io::{self, Read, Seek, SeekFrom};

use symphonia::core::io::MediaSource;
use tokio::sync::mpsc::Receiver;

use super::sounding::Sounding;

pub struct StreamedVoice {
    chunks: Receiver<Vec<u8>>,
    serving: Vec<u8>,
    served: usize,
    silence_bytes: usize,
    sounding: Sounding,
}

impl StreamedVoice {
    #[must_use]
    pub const fn new(chunks: Receiver<Vec<u8>>, silence_bytes: usize, sounding: Sounding) -> Self {
        Self {
            chunks,
            serving: Vec::new(),
            served: 0,
            silence_bytes,
            sounding,
        }
    }

    fn take_the_next_chunk(&mut self) {
        let arrived = self.chunks.try_recv().ok();
        self.sounding.mark(arrived.is_some());
        self.serving = arrived.unwrap_or_else(|| vec![0; self.silence_bytes]);
        self.served = 0;
    }

    fn serve(&mut self, buffer: &mut [u8]) -> usize {
        let remaining = &self.serving[self.served..];
        let count = remaining.len().min(buffer.len());
        buffer[..count].copy_from_slice(&remaining[..count]);
        self.served += count;
        count
    }
}

impl Read for StreamedVoice {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let exhausted = self.served == self.serving.len();
        exhausted.then(|| self.take_the_next_chunk());
        Ok(self.serve(buffer))
    }
}

impl Seek for StreamedVoice {
    fn seek(&mut self, _position: SeekFrom) -> io::Result<u64> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

impl MediaSource for StreamedVoice {
    fn is_seekable(&self) -> bool {
        false
    }

    fn byte_len(&self) -> Option<u64> {
        None
    }
}
