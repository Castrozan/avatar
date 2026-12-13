use twilight_gateway::Event;
use twilight_model::gateway::payload::incoming::GuildCreate;
use twilight_model::guild::Member;
use twilight_model::id::Id;
use twilight_model::voice::VoiceState;

use crate::bridge::room::Bridge;
use crate::presence::{Snowflake, VoiceStateSeen};

pub(super) fn note(bridge: &Bridge, event: &Event) {
    match event {
        Event::GuildCreate(guild) => learn(bridge, guild),
        Event::VoiceStateUpdate(update) => record(bridge, &update.0),
        _ => {}
    }
    bridge.refresh();
}

fn learn(bridge: &Bridge, guild: &GuildCreate) {
    let GuildCreate::Available(guild) = guild else {
        return;
    };
    let place = guild.id.into_nonzero();
    let states = guild.voice_states.iter();
    let states: Vec<_> = states
        .map(|state| seen(place, state, &guild.members))
        .collect();
    bridge.room().presence.replace_guild(place, &states);
}

fn record(bridge: &Bridge, state: &VoiceState) {
    let Some(guild) = state.guild_id else {
        return;
    };
    let seen = seen(guild.into_nonzero(), state, &[]);
    bridge.room().presence.record(seen);
}

fn seen(guild: Snowflake, state: &VoiceState, members: &[Member]) -> VoiceStateSeen {
    VoiceStateSeen {
        guild,
        user: state.user_id.into_nonzero(),
        channel: state.channel_id.map(Id::into_nonzero),
        bot: is_bot(state, members),
    }
}

fn is_bot(state: &VoiceState, members: &[Member]) -> bool {
    let listed = || {
        members
            .iter()
            .find(|member| member.user.id == state.user_id)
    };
    let member = state.member.as_ref().or_else(listed);
    member.is_some_and(|member| member.user.bot)
}
