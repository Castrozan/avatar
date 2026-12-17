use std::path::PathBuf;

use avatar_assets::{AssetLocations, Environment};
use avatar_routing::names::vocabulary::frequency_ranks;
use avatar_transcription::scribe::KeytermSource;
use avatar_transcription::{HttpSender, ScribeClient};

use crate::support::elevenlabs_key::elevenlabs_api_key;

const SCRIBE_ENDPOINT: &str = "https://api.elevenlabs.io/v1/speech-to-text";

pub(super) fn scribe_client<Sender: HttpSender>(
    sender: Sender,
    environment: &impl Environment,
    roster: Option<PathBuf>,
    locations: &AssetLocations,
) -> ScribeClient<Sender> {
    ScribeClient::new(
        sender,
        SCRIBE_ENDPOINT.to_owned(),
        elevenlabs_api_key(environment),
        keyterm_source(roster, locations),
    )
}

fn keyterm_source(roster: Option<PathBuf>, locations: &AssetLocations) -> KeytermSource {
    KeytermSource::new(roster, frequency_ranks(locations))
}

#[cfg(test)]
mod tests;
