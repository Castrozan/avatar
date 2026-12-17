mod connection;
mod directory;

use std::io;
use std::mem;
use std::path::PathBuf;

use avatar_seat::meetings::recording::observation::PageObservation;
use avatar_seat::meetings::recording::ports::{MeetingPage, Pace};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::Value;
use tokio::runtime::Runtime;

use super::pages::PageRequest;
use connection::{Connection, attach_to_a_meeting, open_browser};
pub(super) use directory::browser_directory;

const CONNECT_SLICE_SECONDS: f64 = 0.1;
const STOPPED_FIRST: &str = "stopped before Chrome allowed the connection";

pub(super) struct ChromeMeetingPage {
    runtime: Runtime,
    directory: PathBuf,
    connection: Connection,
}

impl ChromeMeetingPage {
    pub(super) fn unconnected(directory: PathBuf) -> io::Result<Self> {
        Ok(Self {
            runtime: browser_runtime()?,
            directory,
            connection: Connection::Unconnected,
        })
    }

    fn attach_when_needed(&mut self) {
        let parked = Connection::Unavailable(String::new());
        let connection = match mem::replace(&mut self.connection, parked) {
            Connection::Browser(session) => self.runtime.block_on(attach_to_a_meeting(session)),
            other => other,
        };
        self.connection = connection;
    }
}

impl MeetingPage for ChromeMeetingPage {
    fn connect(&mut self, pace: &mut dyn Pace) {
        let directory = self.directory.clone();
        self.connection = opened(&self.runtime, pace, directory);
        self.attach_when_needed();
    }

    fn observe(&mut self) -> Option<PageObservation> {
        self.attach_when_needed();
        let observed = evaluate(&self.runtime, &self.connection, PageRequest::Observe)?;
        serde_json::from_value(observed).ok()
    }

    fn capture_screen(&mut self) -> Option<Vec<u8>> {
        let captured = evaluate(&self.runtime, &self.connection, PageRequest::Capture)?;
        let (_, encoded) = captured.as_str()?.split_once(',')?;
        STANDARD.decode(encoded).ok()
    }

    fn application(&self) -> Option<&'static str> {
        match &self.connection {
            Connection::Attached(_, application) => Some(application.name),
            _ => None,
        }
    }

    fn unavailable_reason(&self) -> Option<String> {
        match &self.connection {
            Connection::Unavailable(reason) => Some(reason.clone()),
            _ => None,
        }
    }
}

fn opened(runtime: &Runtime, pace: &mut dyn Pace, directory: PathBuf) -> Connection {
    let opening = runtime.spawn(open_browser(directory));
    while !opening.is_finished() && pace.wait(CONNECT_SLICE_SECONDS) {}
    if opening.is_finished() {
        let joined = runtime.block_on(opening);
        return joined.unwrap_or_else(|failure| Connection::Unavailable(failure.to_string()));
    }
    opening.abort();
    Connection::Unavailable(STOPPED_FIRST.to_owned())
}

fn evaluate(runtime: &Runtime, connection: &Connection, request: PageRequest) -> Option<Value> {
    let Connection::Attached(reader, application) = connection else {
        return None;
    };
    let expression = application.expression(request);
    runtime.block_on(reader.evaluate(&expression)).ok()
}

fn browser_runtime() -> io::Result<Runtime> {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
}
