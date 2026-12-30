pub mod blood_hex;
pub mod corrections;
pub mod error;
pub mod fallback;
pub mod hex;
pub mod hex_command;
pub mod http;
pub mod running_hex;
pub mod scribe;
pub mod segment;
pub mod spoken_languages;

pub use error::TranscriptionError;
pub use fallback::{transcribe_cloud_first, transcribe_locally, transcribe_locally_first};
pub use hex::{HexClient, hex_discovery_file};
pub use hex_command::HexCommand;
pub use http::{HttpMethod, HttpRequest, HttpResponse, HttpSender, ReqwestSender};
pub use running_hex::RunningHex;
pub use scribe::ScribeClient;
