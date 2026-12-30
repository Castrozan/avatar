use std::io::{self, Write};

use crate::listener::capture::Cut;

pub trait Diagnostics {
    fn note(&mut self, line: &str);

    fn cut(&mut self, source: &str, cut: &Cut) {
        self.note(&cut.described(source));
    }
}

pub struct StandardError;

impl Diagnostics for StandardError {
    fn note(&mut self, line: &str) {
        let _ = writeln!(io::stderr(), "{line}");
    }
}
