use std::path::PathBuf;
use std::time::Duration;

use avatar_control::browser::{PageReader, WebSocketDevToolsSession, browser_debugger_url};

use super::super::pages::{MEETING_APPLICATIONS, MeetingApplication};

const BROWSER_DIRECTORY_VARIABLE: &str = "AVATAR_MEETING_BROWSER_DIRECTORY";
const ACTIVE_PORT_FILE: &str = "DevToolsActivePort";
const CONNECT_LIMIT: Duration = Duration::from_mins(1);
const REQUEST_LIMIT: Duration = Duration::from_secs(10);
const NOT_ALLOWED: &str = "Chrome did not allow the connection within 60 s";

pub(super) enum Connection {
    Unavailable(String),
    Browser(WebSocketDevToolsSession),
    Attached(
        PageReader<WebSocketDevToolsSession>,
        &'static MeetingApplication,
    ),
}

fn browser_directory() -> PathBuf {
    if let Some(directory) = std::env::var_os(BROWSER_DIRECTORY_VARIABLE) {
        return PathBuf::from(directory);
    }
    let home = std::env::var("HOME").map(PathBuf::from).unwrap_or_default();
    if cfg!(target_os = "macos") {
        home.join("Library/Application Support/Google/Chrome")
    } else {
        home.join(".config/google-chrome")
    }
}

fn browser_url() -> Result<String, String> {
    let path = browser_directory().join(ACTIVE_PORT_FILE);
    let text = std::fs::read_to_string(&path)
        .map_err(|failure| format!("{}: {failure}", path.display()))?;
    browser_debugger_url(&text).ok_or_else(|| format!("{} names no browser", path.display()))
}

async fn connect_to_the_browser() -> Result<WebSocketDevToolsSession, String> {
    let url = browser_url()?;
    tokio::time::timeout(CONNECT_LIMIT, WebSocketDevToolsSession::connect(&url))
        .await
        .map_err(|_| NOT_ALLOWED.to_owned())?
        .map_err(|failure| failure.to_string())
}

pub(super) async fn open_browser() -> Connection {
    match connect_to_the_browser().await {
        Ok(session) => Connection::Browser(session),
        Err(reason) => Connection::Unavailable(reason),
    }
}

pub(super) async fn attach_to_a_meeting(mut session: WebSocketDevToolsSession) -> Connection {
    for application in &MEETING_APPLICATIONS {
        match PageReader::attach(session, application.url_fragment, REQUEST_LIMIT).await {
            Ok(Ok(reader)) => return Connection::Attached(reader, application),
            Ok(Err(returned)) => session = returned,
            Err(failure) => return Connection::Unavailable(failure.to_string()),
        }
    }
    Connection::Browser(session)
}
