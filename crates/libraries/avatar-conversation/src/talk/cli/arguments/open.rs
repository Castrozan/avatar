use avatar_floor::quiet::Seat;
use clap::Args;

use super::AgentSpec;
use super::agent::parse_agent;
use crate::talk::state::seat::parse_seat;

#[derive(Debug, Clone, PartialEq, Eq, Default, Args)]
pub struct OpenArguments {
    #[arg(long, overrides_with = "language")]
    pub language: Option<String>,
    #[arg(long, overrides_with = "character")]
    pub character: Option<String>,
    #[arg(
        long,
        overrides_with = "live",
        help = "hold the conversation through a live cloud voice, which streams the microphone to it"
    )]
    pub live: bool,
    #[arg(long, value_name = "HERMES_PROFILE", overrides_with = "holder")]
    pub holder: Option<String>,
    #[arg(
        long,
        value_parser = parse_seat_argument,
        overrides_with = "seat",
        help = "room for this machine's microphone, discord for the Discord call, on the machine that runs its bridge"
    )]
    pub seat: Option<Seat>,
    #[arg(
        long,
        value_name = "NAME",
        overrides_with = "bot",
        help = "Discord bot this agent speaks through in a Discord call; the default bot when left out"
    )]
    pub bot: Option<String>,
    #[arg(long, value_name = "HOST:PANE", value_parser = parse_agent, overrides_with = "agent")]
    pub agent: Option<AgentSpec>,
    #[arg(long, value_name = "TEXT", overrides_with = "brief")]
    pub brief: Option<String>,
}

fn parse_seat_argument(text: &str) -> Result<Seat, String> {
    parse_seat(text).ok_or_else(|| format!("invalid choice: {text:?} (choose from room, discord)"))
}
