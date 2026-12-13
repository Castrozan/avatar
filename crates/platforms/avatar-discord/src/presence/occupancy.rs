use std::collections::{HashMap, HashSet};

use super::Snowflake;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VoiceChannel {
    pub guild: Snowflake,
    pub channel: Snowflake,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceStateSeen {
    pub guild: Snowflake,
    pub user: Snowflake,
    pub channel: Option<Snowflake>,
    pub bot: bool,
}

#[derive(Debug, Default)]
pub struct VoicePresence {
    channels: HashMap<(Snowflake, Snowflake), Snowflake>,
    bots: HashSet<Snowflake>,
}

impl VoicePresence {
    pub fn record(&mut self, seen: VoiceStateSeen) {
        self.bots.extend(seen.bot.then_some(seen.user));
        let place = (seen.guild, seen.user);
        match seen.channel {
            Some(channel) => self.channels.insert(place, channel),
            None => self.channels.remove(&place),
        };
    }

    pub fn replace_guild(&mut self, guild: Snowflake, states: &[VoiceStateSeen]) {
        self.channels.retain(|(known, _), _| *known != guild);
        let inside = states.iter().filter(|seen| seen.guild == guild);
        inside.for_each(|seen| self.record(*seen));
    }

    #[must_use]
    pub fn channel_of(&self, user: Snowflake) -> Option<VoiceChannel> {
        self.channels
            .iter()
            .filter(|((_, occupant), _)| *occupant == user)
            .map(|((guild, _), channel)| VoiceChannel {
                guild: *guild,
                channel: *channel,
            })
            .min_by_key(|place| place.guild)
    }

    #[must_use]
    pub fn occupies(&self, user: Snowflake, place: VoiceChannel) -> bool {
        self.channels.get(&(place.guild, user)) == Some(&place.channel)
    }

    #[must_use]
    pub fn is_bot(&self, user: Snowflake) -> bool {
        self.bots.contains(&user)
    }
}
