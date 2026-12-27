use std::io::{self, Read, Write};

use tokio::runtime::Builder;

use crate::support::hex::fastest_hex;

pub(crate) fn run() -> io::Result<()> {
    let mut pcm = Vec::new();
    io::stdin().lock().read_to_end(&mut pcm)?;
    let client = fastest_hex();
    let runtime = Builder::new_multi_thread().enable_all().build()?;
    let text = runtime
        .block_on(client.transcribe(&pcm, None))
        .map_err(|error| io::Error::other(error.to_string()))?;
    writeln!(io::stdout().lock(), "{text}")
}
