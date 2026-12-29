use crate::presence::Snowflake;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speaker {
    Listener,
    Person,
    Bot,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Audience {
    Everyone,
    ListenerOnly,
}

#[must_use]
pub fn heard(speaker: Speaker, audience: Audience, bots: bool) -> bool {
    match speaker {
        Speaker::Listener => true,
        Speaker::Person => audience == Audience::Everyone,
        Speaker::Bot => bots,
        Speaker::Unknown => false,
    }
}

#[must_use]
pub fn speaker(
    user: Option<Snowflake>,
    listener: Snowflake,
    is_bot: impl FnOnce(Snowflake) -> bool,
) -> Speaker {
    match user {
        None => Speaker::Unknown,
        Some(user) if user == listener => Speaker::Listener,
        Some(user) if is_bot(user) => Speaker::Bot,
        Some(_) => Speaker::Person,
    }
}
