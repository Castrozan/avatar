use twilight_gateway::Event;
use twilight_model::channel::ChannelType;
use twilight_model::gateway::payload::incoming::GuildCreate;
use twilight_model::guild::{Guild, Member};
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
    let mut room = bridge.room();
    room.presence.replace_guild(place, &states);
    room.presence.learn_voice_channels(place, voice_channels(guild));
}

fn voice_channels(guild: &Guild) -> Vec<Snowflake> {
    let voice = [ChannelType::GuildVoice, ChannelType::GuildStageVoice];
    let channels = guild.channels.iter();
    let channels = channels.filter(|channel| voice.contains(&channel.kind));
    channels.map(|channel| channel.id.into_nonzero()).collect()
}

fn record(bridge: &Bridge, state: &VoiceState) {
    let Some(guild) = state.guild_id else {
        return;
    };
    let seen = seen(guild.into_nonzero(), state, &[]);
    bridge.room().presence.record(seen);
}

fn seen(guild: Snowflake, state: &VoiceState, members: &[Member]) -> VoiceStateSeen {
    let member = member_of(state, members);
    VoiceStateSeen {
        guild,
        user: state.user_id.into_nonzero(),
        channel: state.channel_id.map(Id::into_nonzero),
        bot: member.is_some_and(|member| member.user.bot),
        name: member.map(display_name),
    }
}

fn member_of<'a>(state: &'a VoiceState, members: &'a [Member]) -> Option<&'a Member> {
    let listed = || {
        members
            .iter()
            .find(|member| member.user.id == state.user_id)
    };
    state.member.as_ref().or_else(listed)
}

fn display_name(member: &Member) -> String {
    let user = &member.user;
    let name = member.nick.as_ref().or(user.global_name.as_ref());
    name.unwrap_or(&user.name).clone()
}
