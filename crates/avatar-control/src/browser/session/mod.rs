mod answer;
mod dispatch;
mod pump;

use std::future::Future;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::sync::broadcast;

use super::BrowserError;

pub use dispatch::WebSocketDevToolsSession;

pub trait DevToolsSession {
    fn send_and_await_result(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> impl Future<Output = Result<Value, BrowserError>> + Send;

    fn send_to_target_and_await_result(
        &self,
        target_session_id: &str,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> impl Future<Output = Result<Value, BrowserError>> + Send;

    fn subscribe_events(&self) -> broadcast::Receiver<Value>;

    fn close(&self);
}

pub(super) struct Request<'request> {
    method: &'request str,
    params: Value,
    target_session_id: Option<&'request str>,
}

impl<'request> Request<'request> {
    pub(super) fn new(
        method: &'request str,
        params: Value,
        target_session_id: Option<&'request str>,
    ) -> Self {
        Self {
            method,
            params,
            target_session_id,
        }
    }

    pub(super) fn payload(self, message_id: u64) -> Value {
        let payload = json!({ "id": message_id, "method": self.method, "params": self.params });
        scoped_to(payload, self.target_session_id)
    }
}

fn scoped_to(mut payload: Value, target_session_id: Option<&str>) -> Value {
    if let Some(target_session_id) = target_session_id {
        payload["sessionId"] = json!(target_session_id);
    }
    payload
}
