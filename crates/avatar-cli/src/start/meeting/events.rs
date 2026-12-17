use std::io::{self, Write};

use avatar_seat::meetings::recording::ports::Announcer;
use serde_json::Value;

pub(super) struct StandardEvents;

impl Announcer for StandardEvents {
    fn announce(&mut self, event: &Value) {
        let _ = writeln!(io::stdout(), "{event}");
    }
}
