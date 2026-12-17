mod activity;
mod channel;
pub mod exec;
mod files;
mod floor;
mod listener;
pub mod process;
mod system;
mod units;

pub use activity::{ActivityLog, ConsumerLock};
pub use channel::Channel;
pub use files::Files;
pub use floor::{AgentPane, Floor, RoomClaim, RoomClaims};
pub use listener::{ListenerSession, ListeningRequest};
pub use process::{Invocation, ProcessFailure, ProcessOutput, Subprocess};
pub use system::{Clock, Console, Desktop, Environment};
pub use units::{Readiness, Units};

pub trait Boundaries:
    Clock
    + Subprocess
    + Console
    + Environment
    + Files
    + Units
    + Desktop
    + ListenerSession
    + Floor
    + ActivityLog
    + ConsumerLock
    + Channel
    + RoomClaims
{
}

impl<Candidate> Boundaries for Candidate where
    Candidate: Clock
        + Subprocess
        + Console
        + Environment
        + Files
        + Units
        + Desktop
        + ListenerSession
        + Floor
        + ActivityLog
        + ConsumerLock
        + Channel
        + RoomClaims
{
}
