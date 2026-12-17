use super::dispatch::respond;
use crate::names::vocabulary::Vocabulary;
use std::io::{self, BufRead, Write};

pub fn run_json_lines(
    input: impl BufRead,
    mut output: impl Write,
    vocabulary: Option<&Vocabulary>,
) -> io::Result<()> {
    input
        .lines()
        .try_for_each(|line| answer(&line?, vocabulary, &mut output))
}

fn answer(line: &str, vocabulary: Option<&Vocabulary>, output: &mut impl Write) -> io::Result<()> {
    if line.trim().is_empty() {
        return Ok(());
    }
    writeln!(output, "{}", respond(line, vocabulary))?;
    output.flush()
}
