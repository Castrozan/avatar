pub mod addressee;
pub mod channel;
pub mod configuration;
pub mod discord_bots;
pub mod phase;
pub mod seat;

pub const CONVERSATION_TARGET: &str = "avatar-conversation.target";
pub const MEETING_TARGET: &str = "avatar.target";
pub const WINDOW_TARGET: &str = "avatar-window.target";

pub use avatar_floor::agent_pane::HERDR_PANE_VARIABLE as PANE_VARIABLE;

#[must_use]
pub fn this_pane(environment: &impl crate::talk::ports::Environment) -> Option<String> {
    avatar_floor::agent_pane::agent_pane(|name| environment.variable(name))
}
