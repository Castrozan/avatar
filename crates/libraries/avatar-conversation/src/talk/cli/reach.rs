use avatar_host_reach::{ConnectPatience, join, ssh_argv};

use crate::room_reach::{
    CALLER_HOLDS_INPUT_VARIABLE, ForwardedCommand, forwarding_plan, this_host,
};
use crate::talk::failure::TalkFailure;
use crate::talk::ports::exec::relay_unchecked;
use crate::talk::ports::{Console, Environment, Subprocess};
use crate::talk::state::this_pane;

const ROOM_VARIABLE: &str = "AVATAR_ROOM";
const HOST_VARIABLE: &str = "AVATAR_AGENT_HOST";
const LONGEST_SEAT_SECONDS: f64 = 43_200.0;

pub(super) fn on_host(room: &str, command: &[String]) -> Vec<String> {
    ssh_argv(room, ConnectPatience::Command, [join(command)])
}

fn ending_with_its_caller(command: &[String]) -> Vec<String> {
    let held = format!("{CALLER_HOLDS_INPUT_VARIABLE}=1");
    [vec!["env".to_owned(), held], command.to_vec()].concat()
}

pub(super) fn plan_towards(
    environment: &impl Environment,
    room: Option<&str>,
    arguments: &[String],
) -> Option<ForwardedCommand> {
    let configured = environment.variable(HOST_VARIABLE);
    let host = this_host(configured.as_deref(), &environment.hostname());
    let pane = this_pane(environment);
    forwarding_plan(room, &host, arguments, pane.as_deref())
}

pub fn forwarded_from_this_machine(
    boundary: &mut (impl Subprocess + Environment + Console),
    arguments: &[String],
) -> Option<i32> {
    let room = boundary.variable(ROOM_VARIABLE);
    let plan = plan_towards(boundary, room.as_deref(), arguments)?;
    Some(relayed(boundary, &plan))
}

pub(super) fn relayed(boundary: &mut (impl Subprocess + Console), plan: &ForwardedCommand) -> i32 {
    let argv = on_host(&plan.room, &ending_with_its_caller(&plan.command));
    relay_unchecked(boundary, &argv, Some(LONGEST_SEAT_SECONDS))
        .unwrap_or_else(|failure| report_failure(boundary, &failure))
}

fn report_failure(console: &mut impl Console, failure: &TalkFailure) -> i32 {
    console.print_err(&format!("{failure}\n"));
    1
}
