use std::io;
use std::str::FromStr;

use jiff::{SignedDuration, Span, SpanRelativeTo, Timestamp, Unit};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Moment {
    At(Timestamp),
    Ago(SignedDuration),
}

impl Moment {
    pub(crate) fn resolve(self, now: Timestamp) -> io::Result<Timestamp> {
        match self {
            Self::At(timestamp) => Ok(timestamp),
            Self::Ago(duration) => now.checked_sub(duration).map_err(io::Error::other),
        }
    }
}

impl FromStr for Moment {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let trimmed = text.trim();
        trimmed
            .parse::<Timestamp>()
            .map(Self::At)
            .or_else(|_| span_ago(trimmed))
            .map_err(|()| format!("expected an RFC 3339 timestamp or a span ago such as 90m, 2h or 7d, got {text:?}"))
    }
}

fn span_ago(text: &str) -> Result<Moment, ()> {
    let span: Span = text.parse().map_err(drop)?;
    let relative = SpanRelativeTo::days_are_24_hours();
    let seconds = span.total((Unit::Second, relative)).map_err(drop)?;
    let duration = SignedDuration::try_from_secs_f64(seconds).map_err(drop)?;
    if duration.is_negative() {
        return Err(());
    }
    Ok(Moment::Ago(duration))
}
