mod judging;
mod past;
mod question;
mod room;

use std::io::{self, BufRead, Write};

use avatar_routing::names::vocabulary::{Vocabulary, ranks_from_paths};

use judging::Judging;
use past::Past;

fn main() -> io::Result<()> {
    let model = std::env::args().nth(1);
    let mut vocabulary = Vocabularies::default();
    let mut answers = io::stdout().lock();
    for (index, line) in io::stdin().lock().lines().enumerate() {
        let past: Past = serde_json::from_str(&line?)
            .map_err(|_| io::Error::other(format!("past line {index} has another shape")))?;
        let ordinary_words = vocabulary.taken(&past.ordinary_words)?;
        let mut judging = Judging::new(&past, ordinary_words);
        let answer = judging.answer(model.as_deref())?;
        vocabulary.held = judging.into_vocabulary();
        writeln!(answers, "{answer}")?;
    }
    Ok(())
}

#[derive(Default)]
struct Vocabularies {
    paths: String,
    held: Option<Vocabulary>,
}

impl Vocabularies {
    fn taken(&mut self, paths: &str) -> io::Result<Option<Vocabulary>> {
        if self.held.is_none() || self.paths != paths {
            let read = ranks_from_paths(paths)
                .ok_or_else(|| io::Error::other(format!("cannot read the words in {paths}")))?;
            self.held = Some(read);
            paths.clone_into(&mut self.paths);
        }
        Ok(self.held.take())
    }
}
