pub mod python_json;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock};
use std::thread;
use std::time::Duration;

use avatar_wake::addressing::{DecisionEndpoint, DecisionUnavailable};
use reqwest::blocking::Client;
use serde_json::Value;

use crate::clock::monotonic_seconds;
use crate::secret_file::read_trimmed;

pub const URL: &str = "https://api.openai.com/v1/decisions";
pub const TIMEOUT: Duration = Duration::from_secs(3);
const IDLE_CONNECTION: Duration = Duration::from_secs(300);
const KEEPALIVE_PROBE: Duration = Duration::from_secs(15);
const WARM_FOR_SECONDS: f64 = 20.0;

static CLIENT: LazyLock<reqwest::Result<Client>> = LazyLock::new(|| {
    Client::builder()
        .timeout(TIMEOUT)
        .pool_idle_timeout(IDLE_CONNECTION)
        .tcp_keepalive(KEEPALIVE_PROBE)
        .build()
});

fn client() -> Result<&'static Client, String> {
    CLIENT.as_ref().map_err(reason_of)
}

fn reason_of(error: &reqwest::Error) -> String {
    if error.is_timeout() {
        return format!("no answer within {} s", TIMEOUT.as_secs());
    }
    let causes = std::iter::successors(std::error::Error::source(error), |cause| cause.source());
    causes.fold(error.to_string(), |reason, cause| {
        format!("{reason}: {cause}")
    })
}

pub struct DecisionsApi {
    url: String,
    key_file: PathBuf,
    used_at_millis: Arc<AtomicU64>,
}

impl DecisionsApi {
    #[must_use]
    pub fn new(url: impl Into<String>, key_file: impl Into<PathBuf>) -> Self {
        Self {
            url: url.into(),
            key_file: key_file.into(),
            used_at_millis: Arc::default(),
        }
    }

    pub fn warm(&self) {
        if !self.claim_the_connection() {
            return;
        }
        let url = self.url.clone();
        let key_file = self.key_file.clone();
        let _ = thread::Builder::new()
            .name("decisions-warm".to_owned())
            .spawn(move || open_a_connection(&url, &key_file));
    }

    fn claim_the_connection(&self) -> bool {
        let now = millis_of(monotonic_seconds());
        let used = self.used_at_millis.load(Ordering::SeqCst);
        let idle = used == 0 || now.saturating_sub(used) >= millis_of(WARM_FOR_SECONDS);
        idle && self
            .used_at_millis
            .compare_exchange(used, now, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    }

    fn send(&self, body: &Value) -> Result<Value, String> {
        self.used_at_millis
            .store(millis_of(monotonic_seconds()), Ordering::SeqCst);
        let key = read_trimmed(&self.key_file).map_err(|error| error.to_string())?;
        let reply = self
            .post_json(client()?, &key, body)
            .map_err(|error| reason_of(&error))?;
        serde_json::from_slice(&reply).map_err(|error| error.to_string())
    }

    fn post_json(&self, client: &Client, key: &str, body: &Value) -> reqwest::Result<Vec<u8>> {
        let reply = client
            .post(&self.url)
            .header("Content-Type", "application/json")
            .header("Authorization", format!("Bearer {key}"))
            .body(python_json::dumps_request(body))
            .send()?
            .error_for_status()?;
        Ok(reply.bytes()?.to_vec())
    }
}

fn millis_of(seconds: f64) -> u64 {
    Duration::from_secs_f64(seconds.max(0.0)).as_millis().try_into().unwrap_or(u64::MAX)
}

fn open_a_connection(url: &str, key_file: &Path) {
    let (Ok(client), Ok(key)) = (client(), read_trimmed(key_file)) else {
        return;
    };
    let _ = client
        .head(url)
        .header("Authorization", format!("Bearer {key}"))
        .send()
        .and_then(reqwest::blocking::Response::bytes);
}

impl DecisionEndpoint for DecisionsApi {
    fn post(&self, body: &Value) -> Result<Value, DecisionUnavailable> {
        self.send(body)
            .map_err(|reason| DecisionUnavailable { reason })
    }
}
