use avatar_conversation::talk::ports::ActivityLog;
use serde_json::{Map, Value, json};

use crate::support::wake_log::{report_to_log, stamped};

pub(crate) struct LoggedActivity<'room> {
    room: Option<&'room str>,
}

impl<'room> LoggedActivity<'room> {
    pub(crate) const fn in_room(room: Option<&'room str>) -> Self {
        Self { room }
    }

    fn report(&self, phase: &str, details: Map<String, Value>) {
        report_to_log(&stamped(self.room, phase, details));
    }
}

impl ActivityLog for LoggedActivity<'_> {
    fn report_talk(&mut self, action: &str, pane: Option<&str>) {
        let mut details = Map::new();
        details.insert("action".to_owned(), json!(action));
        details.insert("pane".to_owned(), json!(pane));
        self.report("talk", details);
    }

    fn report_speech(&mut self, pane: Option<&str>, details: &Map<String, Value>) {
        let mut record = Map::new();
        record.insert("pane".to_owned(), json!(pane));
        record.extend(details.clone());
        self.report("speech", record);
    }
}
