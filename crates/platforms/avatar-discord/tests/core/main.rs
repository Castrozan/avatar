mod mixing;
mod occupancy;
mod presence;
mod protocol;
mod streaming;

use avatar_discord::presence::Snowflake;

fn identifier(number: u64) -> Snowflake {
    Snowflake::MIN.saturating_add(number)
}
