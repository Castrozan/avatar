use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use avatar_seat::meetings::notes::ports::Notebook;
use serde_json::Value;

const DIGESTS: &str = "digests";
const CAPTURES: &str = "captures";
const PRIVATE_MODE: u32 = 0o600;

pub(super) struct DirectoryNotebook {
    output: PathBuf,
}

impl DirectoryNotebook {
    pub(super) fn create(output: &Path) -> io::Result<Self> {
        let output = std::path::absolute(output)?;
        fs::create_dir_all(output.join(DIGESTS))?;
        fs::create_dir_all(output.join(CAPTURES))?;
        Ok(Self { output })
    }

    pub(super) fn directory(&self) -> &Path {
        &self.output
    }
}

impl Notebook for DirectoryNotebook {
    fn save_capture(&mut self, time: f64, image: &[u8]) -> io::Result<String> {
        let name = format!("{}.jpg", time.floor());
        write_private(&self.output.join(CAPTURES).join(name), image)
    }

    fn write_digest(&mut self, number: usize, lines: &[Value]) -> io::Result<String> {
        let text = jsonl(lines);
        let path = self.output.join(DIGESTS).join(format!("{number:04}.jsonl"));
        write_private(&path, text.as_bytes())
    }

    fn announce(&mut self, event: &Value) {
        let _ = writeln!(io::stdout(), "{event}");
    }
}

fn write_private(path: &Path, content: &[u8]) -> io::Result<String> {
    let mut options = OpenOptions::new();
    options
        .write(true)
        .create(true)
        .truncate(true)
        .mode(PRIVATE_MODE);
    options.open(path)?.write_all(content)?;
    Ok(path.display().to_string())
}

fn jsonl(lines: &[Value]) -> String {
    lines.iter().map(|line| line.to_string() + "\n").collect()
}
