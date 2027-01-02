use std::fmt;
use std::str::FromStr;

const UNKNOWN: &str = "give a Twitch, YouTube or Kick address, such as twitch.tv/CHANNEL, \
                       youtube.com/watch?v=ID, youtube.com/@NAME or kick.com/CHANNEL";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    Twitch(String),
    YouTubeVideo(String),
    YouTubeChannel(String),
    Kick(String),
}

fn is_name(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|it| it.is_ascii_alphanumeric() || "_-.@".contains(it))
}

fn first_segment(path: &str) -> String {
    let end = path.find(['/', '?', '#', '&']).unwrap_or(path.len());
    path[..end].to_owned()
}

fn video_in(path: &str) -> Option<String> {
    let after = |mark: &str| path.split_once(mark).map(|(_, rest)| first_segment(rest));
    after("?v=")
        .or_else(|| after("&v="))
        .or_else(|| path.strip_prefix("live/").map(first_segment))
}

fn youtube(path: &str) -> Place {
    video_in(path).map_or_else(
        || Place::YouTubeChannel(first_segment(path)),
        Place::YouTubeVideo,
    )
}

impl FromStr for Place {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let bare = text.split_once("://").map_or(text, |(_, rest)| rest);
        let bare = bare.strip_prefix("www.").unwrap_or(bare);
        let (site, path) = bare.split_once('/').ok_or(UNKNOWN)?;
        let place = match site {
            "twitch.tv" => Self::Twitch(first_segment(path).to_lowercase()),
            "kick.com" => Self::Kick(first_segment(path).to_lowercase()),
            "youtu.be" => Self::YouTubeVideo(first_segment(path)),
            "youtube.com" | "m.youtube.com" => youtube(path),
            _ => return Err(UNKNOWN.to_owned()),
        };
        if is_name(place.name()) {
            Ok(place)
        } else {
            Err(UNKNOWN.to_owned())
        }
    }
}

impl Place {
    pub(crate) fn name(&self) -> &str {
        match self {
            Self::Twitch(name)
            | Self::YouTubeVideo(name)
            | Self::YouTubeChannel(name)
            | Self::Kick(name) => name,
        }
    }
}

impl fmt::Display for Place {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let site = match self {
            Self::Twitch(_) => "twitch",
            Self::YouTubeVideo(_) | Self::YouTubeChannel(_) => "youtube",
            Self::Kick(_) => "kick",
        };
        write!(formatter, "{site}:{}", self.name())
    }
}
