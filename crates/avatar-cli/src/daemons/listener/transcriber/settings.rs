use avatar_assets::Environment;
use avatar_transcription::scribe::KeytermSource;
use avatar_transcription::{HttpSender, ScribeClient};

use crate::support::elevenlabs_key::elevenlabs_api_key;

const SCRIBE_ENDPOINT: &str = "https://api.elevenlabs.io/v1/speech-to-text";

pub(super) fn scribe_client<Sender: HttpSender>(
    sender: Sender,
    environment: &impl Environment,
    keyterms: KeytermSource,
) -> ScribeClient<Sender> {
    ScribeClient::new(
        sender,
        SCRIBE_ENDPOINT.to_owned(),
        elevenlabs_api_key(environment),
        keyterms,
    )
}
