use std::io::{self, Write};

use avatar_listening::listener::capture::Cut;
use avatar_listening::listener::diagnostics::Diagnostics;
use serde_json::{Map, json};

use crate::support::wake_log::{report_to_log, stamped};

#[derive(Clone, Copy)]
pub(super) struct StandardErrorNotes;

impl Diagnostics for StandardErrorNotes {
    fn note(&mut self, line: &str) {
        let _ = writeln!(io::stderr(), "{line}");
    }

    fn cut(&mut self, source: &str, cut: &Cut) {
        self.note(&cut.described(source));
        let details = Map::from_iter([
            ("source".to_owned(), json!(source)),
            ("part".to_owned(), json!(cut.part.name())),
            ("started_at".to_owned(), json!(cut.started_at)),
            ("seconds".to_owned(), json!(cut.seconds)),
            ("closest".to_owned(), json!(cut.closest)),
            ("needed".to_owned(), json!(cut.needed)),
        ]);
        report_to_log(&stamped(None, "cut", details));
    }
}
