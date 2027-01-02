use std::io::{self, Write};
use std::process::ExitCode;
use std::time::Duration;

use avatar_chat::{Batch, Place, Watching, watch};
use clap::Args;
use tokio::runtime::Builder;

const EVERY_SECONDS: u64 = 20;
const MOST_MESSAGES: usize = 5;

#[derive(Args)]
pub(crate) struct ChatOptions {
    #[arg(help = "twitch.tv/CHANNEL, youtube.com/watch?v=ID, youtube.com/@NAME or kick.com/CHANNEL")]
    place: Place,
    #[arg(long = "name", value_name = "NAME", help = "A name viewers call you by; repeatable")]
    names: Vec<String>,
    #[arg(long, value_name = "SECONDS", default_value_t = EVERY_SECONDS, value_parser = clap::value_parser!(u64).range(1..))]
    every: u64,
    #[arg(long, value_name = "COUNT", default_value_t = MOST_MESSAGES)]
    most: usize,
}

fn print_batch(batch: &Batch) {
    let printed = serde_json::to_string(batch)
        .map_err(io::Error::from)
        .and_then(|line| writeln!(io::stdout().lock(), "{line}"));
    if printed.is_err() {
        std::process::exit(0);
    }
}

pub(crate) fn run(options: ChatOptions) -> io::Result<ExitCode> {
    let watching = Watching {
        place: options.place,
        called: options.names,
        every: Duration::from_secs(options.every),
        most: options.most,
    };
    let runtime = Builder::new_current_thread().enable_all().build()?;
    let ended = runtime.block_on(watch(&watching, print_batch));
    Err(io::Error::other(ended.to_string()))
}
