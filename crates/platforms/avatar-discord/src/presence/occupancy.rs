use std::collections::{HashMap, HashSet};

use super::Snowflake;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VoiceChannel {
    pub guild: Snowflake,
    pub channel: Snowflake,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceStateSeen {
    pub guild: Snowflake,
    pub user: Snowflake,
    pub channel: Option<Snowflake>,
    pub bot: bool,
    pub name: Option<String>,
}

#[derive(Debug, Default)]
pub struct VoicePresence {
    channels: HashMap<(Snowflake, Snowflake), Snowflake>,
    bots: HashSet<Snowflake>,
    names: HashMap<Snowflake, String>,
    voice_channels: HashMap<Snowflake, Snowflake>,
}

impl VoicePresence {
    pub fn record(&mut self, seen: VoiceStateSeen) {
        self.bots.extend(seen.bot.then_some(seen.user));
        if let Some(name) = seen.name {
            self.names.insert(seen.user, name);
        }
        let place = (seen.guild, seen.user);
        match seen.channel {
            Some(channel) => self.channels.insert(place, channel),
            None => self.channels.remove(&place),
        };
    }

    pub fn replace_guild(&mut self, guild: Snowflake, states: &[VoiceStateSeen]) {
        self.channels.retain(|(known, _), _| *known != guild);
        let inside = states.iter().filter(|seen| seen.guild == guild);
        inside.for_each(|seen| self.record(seen.clone()));
    }

    pub fn learn_voice_channels(&mut self, guild: Snowflake, channels: Vec<Snowflake>) {
        self.voice_channels.retain(|_, known| *known != guild);
        self.voice_channels
            .extend(channels.into_iter().map(|channel| (channel, guild)));
    }

    #[must_use]
    pub fn voice_channel(&self, channel: Snowflake) -> Option<VoiceChannel> {
        let guild = *self.voice_channels.get(&channel)?;
        Some(VoiceChannel { guild, channel })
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
    pub fn occupants(&self, place: VoiceChannel) -> Vec<Snowflake> {
        let inside = self.channels.iter();
        let inside = inside.filter(|((guild, _), channel)| {
            *guild == place.guild && **channel == place.channel
        });
        let mut users: Vec<_> = inside.map(|((_, user), _)| *user).collect();
        users.sort_unstable();
        users
    }

    #[must_use]
    pub fn people_in(&self, place: VoiceChannel) -> usize {
        let occupants = self.occupants(place);
        occupants.iter().filter(|user| !self.is_bot(**user)).count()
    }

    #[must_use]
    pub fn is_bot(&self, user: Snowflake) -> bool {
        self.bots.contains(&user)
    }

    #[must_use]
    pub fn name_of(&self, user: Snowflake) -> String {
        self.names
            .get(&user)
            .cloned()
            .unwrap_or_else(|| user.to_string())
    }
}
