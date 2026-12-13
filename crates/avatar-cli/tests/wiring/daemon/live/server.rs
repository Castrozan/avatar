use std::io;
use std::net::SocketAddr;
use std::sync::mpsc::{Receiver, Sender, channel};

use std::sync::{Arc, Mutex, PoisonError};
use tokio::net::TcpListener;

use axum::Router;
use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::http::{HeaderMap, Method, Uri};
use axum::response::Response;
use axum::routing::get;
use serde_json::Value;

use super::heard::Heard;
use super::script::{frame_of, replies_to, rest_reply};
use super::server_thread::spawned;

pub(super) struct Channels {
    pub(super) requests: Sender<(String, Value)>,
    pub(super) messages: Sender<Value>,
}

struct Recorder {
    address: SocketAddr,
    channels: Mutex<Channels>,
}

type Shared = Arc<Recorder>;

fn channels_of(recorder: &Recorder) -> std::sync::MutexGuard<'_, Channels> {
    recorder
        .channels
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

type Request = (Method, Uri, HeaderMap, String);

fn key_of(headers: &HeaderMap) -> String {
    let key = headers.get("xi-api-key");
    let text = key.and_then(|value| value.to_str().ok());
    text.unwrap_or_default().to_owned()
}

async fn rest(State(recorder): State<Shared>, request: Request) -> String {
    let (method, uri, headers, body) = request;
    let sent = serde_json::from_str(&body).unwrap_or_default();
    let _ = channels_of(&recorder)
        .requests
        .send((key_of(&headers), sent));
    rest_reply(&method, uri.path(), recorder.address).to_string()
}

async fn send_all(socket: &mut WebSocket, replies: Vec<Value>) {
    for reply in replies {
        let _ = socket.send(frame_of(&reply)).await;
    }
}

async fn converse(mut socket: WebSocket, recorder: Shared) {
    while let Some(Ok(Message::Text(text))) = socket.recv().await {
        let message: Value = serde_json::from_str(text.as_str()).unwrap_or_default();
        let replies = replies_to(&message);
        let _ = channels_of(&recorder).messages.send(message);
        send_all(&mut socket, replies).await;
    }
}

async fn upgrade(State(recorder): State<Shared>, socket: WebSocketUpgrade) -> Response {
    socket.on_upgrade(move |connection| converse(connection, recorder))
}

pub(super) async fn serve(listener: TcpListener, address: SocketAddr, channels: Channels) {
    let channels = Mutex::new(channels);
    let recorder = Arc::new(Recorder { address, channels });
    let routes = Router::new().route("/socket", get(upgrade)).fallback(rest);
    let _ = axum::serve(listener, routes.with_state(recorder)).await;
}

pub(super) struct MockLive {
    pub(super) address: SocketAddr,
    requests: Receiver<(String, Value)>,
    messages: Receiver<Value>,
}

impl MockLive {
    pub(super) fn start() -> io::Result<Self> {
        let ((request_sender, requests), (message_sender, messages)) = (channel(), channel());
        let address = spawned(Channels {
            requests: request_sender,
            messages: message_sender,
        })?;
        Ok(Self {
            address,
            requests,
            messages,
        })
    }

    pub(super) fn heard(self) -> Heard {
        let (api_keys, bodies) = self.requests.try_iter().unzip();
        Heard {
            api_keys,
            bodies,
            messages: self.messages.try_iter().collect(),
        }
    }
}
