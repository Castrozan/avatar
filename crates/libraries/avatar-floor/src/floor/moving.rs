use std::io;
use std::path::Path;

use super::remote::RemoteAgent;
use crate::{addressee, channel};

pub fn follow_session(directory: &Path, from: &str, agent: &RemoteAgent) -> io::Result<()> {
    let host = agent.host.as_deref();
    channel::move_member(directory, from, &agent.pane, host)?;
    addressee::move_holder(directory, from, &agent.pane, host)
}
