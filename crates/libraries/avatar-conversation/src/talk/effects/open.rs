use avatar_floor::quiet::Seat;
use avatar_holder::default_holder::listener_settings;
use avatar_listening::conversation_state::ListenerPurpose;
use serde_json::{Map, Value, json};

use super::{close_conversation, show_chosen_character, status};
use crate::talk::cli::arguments::OpenArguments;
use crate::talk::failure::TalkFailure;
use crate::talk::ports::{Boundaries, ListeningRequest, Readiness, Units};
use crate::talk::state::CONVERSATION_TARGET;
use crate::talk::state::channel::join_channel;
use crate::talk::state::discord_bots::{forget_all, register};
use crate::talk::state::seat::{current, human_source, seat_name};
use crate::talk::surfaces::discord;
use crate::talk::surfaces::seat_preparation::prepare;

fn conversation_settings(open: &OpenArguments, seat: Seat) -> Map<String, Value> {
    let mut settings = Map::new();
    settings.insert("language".to_owned(), json!(open.language));
    settings.insert("barge_in".to_owned(), json!(true));
    settings.insert("seat".to_owned(), json!(seat_name(seat)));
    if let Some(bot) = &open.bot {
        settings.insert("bot".to_owned(), json!(bot));
    }
    settings.extend(listener_settings(
        open.holder.as_deref(),
        open.character.as_deref(),
    ));
    settings
}

pub fn enlist(
    boundary: &mut impl Boundaries,
    seat: Seat,
    bot: Option<&str>,
    afresh: bool,
) -> Result<(), TalkFailure> {
    if seat != Seat::Discord {
        return Ok(());
    }
    if afresh {
        forget_all(boundary)?;
    }
    register(boundary, bot)
}

pub fn bring_up_room(units: &mut impl Units, seat: Seat) -> Result<(), TalkFailure> {
    let checks = [Readiness::ControlServer, Readiness::SeatMicrophone(seat)];
    units.bring_up(CONVERSATION_TARGET, &checks)
}

fn start_conversation(
    boundary: &mut impl Boundaries,
    open: &OpenArguments,
    seat: Seat,
) -> Result<(), TalkFailure> {
    bring_up_room(boundary, seat)?;
    prepare(boundary, seat, open.bot.as_deref())?;
    show_chosen_character(boundary, open)?;
    boundary.begin_listening(&ListeningRequest {
        purpose: ListenerPurpose::Conversation,
        human_source: human_source(seat, open.bot.as_deref()),
        settings: conversation_settings(open, seat),
    })?;
    enlist(boundary, seat, open.bot.as_deref(), true)?;
    join_channel(boundary)
}

pub fn open_conversation(
    boundary: &mut impl Boundaries,
    open: &OpenArguments,
) -> Result<(), TalkFailure> {
    let seat = open.seat.unwrap_or(Seat::Room);
    if let Err(failure) = start_conversation(boundary, open, seat) {
        abandon(boundary, seat, open.bot.as_deref())?;
        return Err(failure);
    }
    status(boundary)
}

fn abandon(
    boundary: &mut impl Boundaries,
    seat: Seat,
    open_bot: Option<&str>,
) -> Result<(), TalkFailure> {
    if seat == Seat::Discord {
        discord::leave_all(boundary, open_bot);
    }
    close_conversation(boundary)
}

pub fn keep_conversation_open(
    boundary: &mut impl Boundaries,
    open: &OpenArguments,
) -> Result<(), TalkFailure> {
    let seat = current(boundary)?;
    prepare(boundary, seat, open.bot.as_deref())?;
    enlist(boundary, seat, open.bot.as_deref(), false)?;
    show_chosen_character(boundary, open)?;
    join_channel(boundary)?;
    status(boundary)
}
