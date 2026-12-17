use std::fs::{DirBuilder, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use avatar_adapters::archive::state_directory;
use avatar_seat::meetings::recording::ports::CaptureShelf;

const CAPTURES: &str = "captures";
const DIRECTORY_MODE: u32 = 0o700;
const FILE_MODE: u32 = 0o600;

pub(super) struct DirectoryShelf {
    root: PathBuf,
}

impl DirectoryShelf {
    pub(super) fn in_the_state_directory() -> Self {
        Self {
            root: state_directory().join(CAPTURES),
        }
    }
}

impl CaptureShelf for DirectoryShelf {
    fn save_capture(&mut self, meeting: i64, time: f64, image: &[u8]) -> io::Result<String> {
        let directory = self.root.join(meeting.to_string());
        DirBuilder::new()
            .recursive(true)
            .mode(DIRECTORY_MODE)
            .create(&directory)?;
        write_private(&directory.join(format!("{}.jpg", time.floor())), image)
    }
}

fn write_private(path: &Path, content: &[u8]) -> io::Result<String> {
    let mut options = OpenOptions::new();
    options
        .write(true)
        .create(true)
        .truncate(true)
        .mode(FILE_MODE);
    options.open(path)?.write_all(content)?;
    Ok(path.display().to_string())
}
