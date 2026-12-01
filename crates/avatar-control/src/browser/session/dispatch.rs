use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use futures_util::StreamExt;
use serde_json::Value;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use tokio::sync::{broadcast, oneshot};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;

use super::pump::{PendingAnswers, Socket, read_messages, write_messages};

use super::answer::settle_answer;
use super::{DevToolsSession, Request};
use crate::browser::BrowserError;

const EVENT_CAPACITY: usize = 256;

pub struct WebSocketDevToolsSession {
    outgoing: UnboundedSender<Message>,
    pending: PendingAnswers,
    events: broadcast::Sender<Value>,
    last_message_id: AtomicU64,
}

impl WebSocketDevToolsSession {
    pub async fn connect(debugger_url: &str) -> Result<Self, BrowserError> {
        let (socket, _response) = connect_async(debugger_url).await?;
        Ok(Self::from_socket(socket))
    }

    fn from_socket(socket: Socket) -> Self {
        let (sink, stream) = socket.split();
        let (outgoing, outgoing_receiver) = unbounded_channel();
        let pending = PendingAnswers::default();
        let events = broadcast::channel(EVENT_CAPACITY).0;
        tokio::spawn(write_messages(sink, outgoing_receiver));
        tokio::spawn(read_messages(stream, Arc::clone(&pending), events.clone()));
        Self::new(outgoing, pending, events)
    }

    fn new(
        outgoing: UnboundedSender<Message>,
        pending: PendingAnswers,
        events: broadcast::Sender<Value>,
    ) -> Self {
        Self {
            outgoing,
            pending,
            events,
            last_message_id: AtomicU64::new(0),
        }
    }

    async fn send_request(&self, message_id: u64, payload: &Value) -> oneshot::Receiver<Value> {
        let (answer_sender, answer_receiver) = oneshot::channel();
        self.pending.lock().await.insert(message_id, answer_sender);
        let _ = self.outgoing.send(Message::text(payload.to_string()));
        answer_receiver
    }

    async fn exchange(
        &self,
        request: Request<'_>,
        timeout: Duration,
    ) -> Result<Value, BrowserError> {
        let message_id = self.last_message_id.fetch_add(1, Ordering::Relaxed) + 1;
        let method = request.method;
        let payload = request.payload(message_id);
        let answer = self.send_request(message_id, &payload).await;
        let received = tokio::time::timeout(timeout, answer).await.ok();
        self.pending.lock().await.remove(&message_id);
        settle_answer(received.and_then(Result::ok), method)
    }
}

impl DevToolsSession for WebSocketDevToolsSession {
    async fn send_and_await_result(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value, BrowserError> {
        self.exchange(Request::new(method, params, None), timeout)
            .await
    }

    async fn send_to_target_and_await_result(
        &self,
        target_session_id: &str,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value, BrowserError> {
        let request = Request::new(method, params, Some(target_session_id));
        self.exchange(request, timeout).await
    }

    fn subscribe_events(&self) -> broadcast::Receiver<Value> {
        self.events.subscribe()
    }

    fn close(&self) {
        let _ = self.outgoing.send(Message::Close(None));
    }
}
