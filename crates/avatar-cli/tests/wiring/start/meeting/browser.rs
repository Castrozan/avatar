use std::future::IntoFuture;
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use axum::Router;
use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::IntoResponse;
use axum::routing::get;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tokio::runtime::Runtime;

pub(super) const BROWSER_PATH: &str = "/devtools/browser/fake";
pub(super) const SCREEN_IMAGE: &[u8] = b"a picture of the shared screen";
const CALL_ADDRESS: &str = "https://meet.google.com/abc-defg-hij";

pub(super) struct FakeCall {
    pub(super) port: u16,
    pub(super) left: Arc<AtomicBool>,
}

fn call_router(left: &Arc<AtomicBool>) -> Router {
    let route = get(upgrade).with_state(Arc::clone(left));
    Router::new().route(BROWSER_PATH, route)
}

pub(super) fn serve_call() -> io::Result<FakeCall> {
    let runtime = Runtime::new()?;
    let left = Arc::new(AtomicBool::new(false));
    let listener = runtime.block_on(TcpListener::bind("127.0.0.1:0"))?;
    let port = listener.local_addr()?.port();
    let router = call_router(&left);
    thread::spawn(move || runtime.block_on(axum::serve(listener, router).into_future()));
    Ok(FakeCall { port, left })
}

async fn upgrade(
    State(left): State<Arc<AtomicBool>>,
    upgrade: WebSocketUpgrade,
) -> impl IntoResponse {
    upgrade.on_upgrade(move |socket| relay(socket, left))
}

async fn relay(mut socket: WebSocket, left: Arc<AtomicBool>) {
    while let Some(Ok(Message::Text(text))) = socket.recv().await
        && answer(&mut socket, &left, text.as_str()).await
    {}
}

async fn answer(socket: &mut WebSocket, left: &AtomicBool, text: &str) -> bool {
    let request: Value = serde_json::from_str(text).unwrap_or_default();
    let result = result_for(&request, left.load(Ordering::SeqCst));
    let reply = json!({"id": request["id"], "result": result}).to_string();
    socket.send(Message::Text(reply.into())).await.is_ok()
}

fn result_for(request: &Value, left: bool) -> Value {
    match request["method"].as_str() {
        Some("Target.getTargets") => {
            json!({"targetInfos": [{"targetId": "call", "type": "page", "url": CALL_ADDRESS}]})
        }
        Some("Target.attachToTarget") => json!({"sessionId": "call-page"}),
        _ => json!({"result": {"value": evaluated(request, left)}}),
    }
}

fn evaluated(request: &Value, left: bool) -> Value {
    let expression = request["params"]["expression"].as_str();
    let capture = expression.is_some_and(|script| script.ends_with("(\"capture\")"));
    match (capture, left) {
        (true, _) => json!(format!(
            "data:image/jpeg;base64,{}",
            STANDARD.encode(SCREEN_IMAGE)
        )),
        (false, true) => json!({"in_call": false}),
        (false, false) => in_call(),
    }
}

fn in_call() -> Value {
    json!({"in_call": true, "muted": false, "captions_visible": true, "presenter": "Grace",
        "captions": [{"speaker": "Ada", "text": "zibble wobber"},
            {"speaker": "Grace", "text": "plonk farrow"}],
        "screen": vec![40; 576]})
}
