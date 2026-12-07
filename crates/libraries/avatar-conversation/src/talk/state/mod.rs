pub mod addressee;
pub mod channel;
pub mod configuration;
pub mod phase;
pub mod seat;

pub const CONVERSATION_TARGET: &str = "avatar-conversation.target";
pub const MEETING_TARGET: &str = "avatar.target";
pub const WINDOW_TARGET: &str = "avatar-window.target";

pub const PANE_VARIABLE: &str = "HERDR_PANE_ID";

#[must_use]
pub fn this_pane(environment: &impl crate::talk::ports::Environment) -> Option<String> {
    environment.variable(PANE_VARIABLE)
}
