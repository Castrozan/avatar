pub mod python_json;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock};
use std::thread;
use std::time::Duration;

use avatar_wake::addressing::{DecisionEndpoint, DecisionUnavailable};
use reqwest::blocking::{Client, RequestBuilder};
use serde_json::Value;

use crate::clock::monotonic_seconds;
use crate::secret_file::read_trimmed;

pub const URL: &str = "https://api.openai.com/v1/decisions";
pub const CLOUD_TIMEOUT: Duration = Duration::from_secs(3);
pub const LOCAL_TIMEOUT: Duration = Duration::from_secs(15);
pub const CONVERSATION_PATIENCE: Duration = Duration::from_secs(5);
const IDLE_CONNECTION: Duration = Duration::from_secs(300);
const KEEPALIVE_PROBE: Duration = Duration::from_secs(15);
const WARM_FOR_SECONDS: f64 = 20.0;
const MODEL_UNLOADS_AFTER_SECONDS: f64 = 600.0;

static CLIENT: LazyLock<reqwest::Result<Client>> = LazyLock::new(|| {
    Client::builder()
        .pool_idle_timeout(IDLE_CONNECTION)
        .tcp_keepalive(KEEPALIVE_PROBE)
        .build()
});

fn client() -> Result<&'static Client, String> {
    CLIENT.as_ref().map_err(reason_of)
}

fn reason_of(error: &reqwest::Error) -> String {
    let causes = std::iter::successors(std::error::Error::source(error), |cause| cause.source());
    causes.fold(error.to_string(), |reason, cause| {
        format!("{reason}: {cause}")
    })
}

#[derive(Clone)]
pub struct DecisionsApi {
    url: String,
    key_file: Option<PathBuf>,
    timeout: Duration,
    used_at_millis: Arc<AtomicU64>,
    asked_at_millis: Arc<AtomicU64>,
}

impl DecisionsApi {
    #[must_use]
    pub fn new(url: impl Into<String>, key_file: impl Into<PathBuf>) -> Self {
        Self {
            url: url.into(),
            key_file: Some(key_file.into()),
            timeout: CLOUD_TIMEOUT,
            used_at_millis: Arc::default(),
            asked_at_millis: Arc::default(),
        }
    }

    #[must_use]
    pub fn on_this_machine(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            key_file: None,
            timeout: LOCAL_TIMEOUT,
            used_at_millis: Arc::default(),
            asked_at_millis: Arc::default(),
        }
    }

    #[must_use]
    pub fn within(&self, patience: Duration) -> Self {
        if self.model_may_be_loading() {
            return self.clone();
        }
        Self {
            timeout: self.timeout.min(patience),
            ..self.clone()
        }
    }

    fn model_may_be_loading(&self) -> bool {
        let asked = self.asked_at_millis.load(Ordering::SeqCst);
        let since = millis_of(monotonic_seconds()).saturating_sub(asked);
        asked == 0 || since >= millis_of(MODEL_UNLOADS_AFTER_SECONDS)
    }

    pub fn warm(&self) {
        if !self.claim_the_connection() {
            return;
        }
        let url = self.url.clone();
        let key_file = self.key_file.clone();
        let timeout = self.timeout;
        let _ = thread::Builder::new()
            .name("decisions-warm".to_owned())
            .spawn(move || open_a_connection(&url, key_file.as_deref(), timeout));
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

    fn reason(&self, error: &reqwest::Error) -> String {
        if error.is_timeout() {
            return format!("no answer within {} s", self.timeout.as_secs());
        }
        reason_of(error)
    }

    fn send(&self, body: &Value) -> Result<Value, String> {
        let now = millis_of(monotonic_seconds());
        self.used_at_millis.store(now, Ordering::SeqCst);
        self.asked_at_millis.store(now, Ordering::SeqCst);
        let request = authorized(client()?.post(&self.url), self.key_file.as_deref())?
            .timeout(self.timeout);
        let reply = post_json(request, body).map_err(|error| self.reason(&error))?;
        serde_json::from_slice(&reply).map_err(|error| error.to_string())
    }
}

fn authorized(request: RequestBuilder, key_file: Option<&Path>) -> Result<RequestBuilder, String> {
    let Some(key_file) = key_file else {
        return Ok(request);
    };
    let key = read_trimmed(key_file).map_err(|error| error.to_string())?;
    Ok(request.header("Authorization", format!("Bearer {key}")))
}

fn post_json(request: RequestBuilder, body: &Value) -> reqwest::Result<Vec<u8>> {
    let reply = request
        .header("Content-Type", "application/json")
        .body(python_json::dumps_request(body))
        .send()?
        .error_for_status()?;
    Ok(reply.bytes()?.to_vec())
}

fn millis_of(seconds: f64) -> u64 {
    Duration::from_secs_f64(seconds.max(0.0))
        .as_millis()
        .try_into()
        .unwrap_or(u64::MAX)
}

fn open_a_connection(url: &str, key_file: Option<&Path>, timeout: Duration) {
    let Ok(request) = client().and_then(|client| authorized(client.head(url), key_file)) else {
        return;
    };
    let _ = request
        .timeout(timeout)
        .send()
        .and_then(reqwest::blocking::Response::bytes);
}

impl DecisionEndpoint for DecisionsApi {
    fn post(&self, body: &Value) -> Result<Value, DecisionUnavailable> {
        self.send(body)
            .map_err(|reason| DecisionUnavailable { reason })
    }
}
