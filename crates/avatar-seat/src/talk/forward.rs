use avatar_floor::agent_pane::{agent_pane, as_the_caller, caller_host};

use super::carry::{Environment, RemoteTalk};
use super::quoting::shell_join;
use super::{HOST_ENVIRONMENT_VARIABLE, LONGEST_SEAT_SECONDS};
use crate::edges::EdgeFailure;

fn as_this_caller(environment: &Environment) -> Vec<String> {
    let variable = |name: &str| environment.get(name).cloned();
    let host = caller_host(variable).or_else(|| variable(HOST_ENVIRONMENT_VARIABLE));
    as_the_caller(agent_pane(variable).as_deref(), host.as_deref())
}

pub(crate) fn forward_command(talk: &RemoteTalk<'_>, arguments: &[String]) -> Vec<String> {
    let caller = as_this_caller(talk.environment);
    let remote = [caller, vec!["avatar".to_owned()], arguments.to_vec()].concat();
    let reach = ["ssh", "-o", "BatchMode=yes", "-o", "ConnectTimeout=10"].map(str::to_owned);
    let host = talk.local.config.avatar_host.clone();
    reach
        .into_iter()
        .chain([host, shell_join(&remote)])
        .collect()
}

pub(crate) fn forward(talk: &RemoteTalk<'_>, arguments: &[String]) -> Result<i32, EdgeFailure> {
    let command = forward_command(talk, arguments);
    let ran = talk
        .local
        .processes
        .run(&command, LONGEST_SEAT_SECONDS, false)?;
    Ok(ran.code)
}
