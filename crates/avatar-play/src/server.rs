use std::io;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use axum::Router;
use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::http::header::{HOST, ORIGIN};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use futures_util::{SinkExt, StreamExt};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, UnixListener, UnixStream};
use tokio::sync::{Notify, mpsc};
use tokio::time::{Instant, sleep, timeout};

use crate::protocol::{self, Outcome};
use crate::seat::{Answer, Request};
use crate::table::{Move, Table};

const RESULT_WAIT: Duration = Duration::from_secs(20);
const SETTLE: Duration = Duration::from_millis(700);
const BETWEEN_CHATTER: Duration = Duration::from_secs(20);
const LONGEST_EMPTY: Duration = Duration::from_secs(30 * 60);
const LOCAL_HOSTS: [&str; 3] = ["127.0.0.1", "localhost", "[::1]"];
const NOTHING_YET: &str = "Nothing to answer yet; the game's next turn arrives in this session by itself.";

pub struct Player {
    pub name: String,
    pub tell: Box<dyn Fn(&str) + Send + Sync>,
}

struct Shared {
    table: Mutex<Table>,
    changed: Notify,
    closed: Notify,
    waiters: AtomicUsize,
    player: Player,
}

impl Shared {
    fn table(&self) -> MutexGuard<'_, Table> {
        self.table.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

struct Waiter<'a>(&'a Shared);

impl<'a> Waiter<'a> {
    fn new(shared: &'a Shared) -> Self {
        shared.waiters.fetch_add(1, Ordering::SeqCst);
        Self(shared)
    }
}

impl Drop for Waiter<'_> {
    fn drop(&mut self) {
        self.0.waiters.fetch_sub(1, Ordering::SeqCst);
        self.0.changed.notify_waiters();
    }
}

pub async fn serve(address: SocketAddr, socket: PathBuf, player: Player) -> io::Result<()> {
    let listener = TcpListener::bind(address).await?;
    let seat = bind_seat(&socket)?;
    let shared = Arc::new(Shared {
        table: Mutex::default(),
        changed: Notify::new(),
        closed: Notify::new(),
        waiters: AtomicUsize::new(0),
        player,
    });
    let router = Router::new()
        .fallback(connect)
        .with_state(Arc::clone(&shared));
    let games = axum::serve(listener, router);
    let ended = tokio::select! {
        served = games => served,
        accepted = answer_requests(&seat, &shared) => accepted,
        () = push_news(&shared) => Ok(()),
        () = empty_for_long(&shared) => Ok(()),
        () = shared.closed.notified() => Ok(()),
    };
    let _ = std::fs::remove_file(&socket);
    ended
}

fn bind_seat(socket: &Path) -> io::Result<UnixListener> {
    if std::os::unix::net::UnixStream::connect(socket).is_ok() {
        return Err(io::Error::other("a game table is already open"));
    }
    match std::fs::remove_file(socket) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    UnixListener::bind(socket)
}

fn is_local(authority: &str) -> bool {
    let local = |host: &str| {
        let port = authority.strip_prefix(host);
        port.is_some_and(|rest| rest.is_empty() || rest.starts_with(':'))
    };
    LOCAL_HOSTS.into_iter().any(local)
}

fn from_this_machine(headers: &HeaderMap) -> bool {
    let text = |name| headers.get(name).map(|value| value.to_str().unwrap_or("?"));
    let host_is_local = text(HOST).is_none_or(is_local);
    let origin_is_local = text(ORIGIN).is_none_or(|origin| {
        let authority = origin.split_once("://").map(|(_, rest)| rest);
        authority.is_some_and(is_local)
    });
    host_is_local && origin_is_local
}

async fn connect(
    State(shared): State<Arc<Shared>>,
    headers: HeaderMap,
    upgrade: WebSocketUpgrade,
) -> Response {
    if !from_this_machine(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    upgrade.on_upgrade(move |websocket| host_game(shared, websocket))
}

async fn host_game(shared: Arc<Shared>, websocket: WebSocket) {
    let (mut sink, mut stream) = websocket.split();
    let (outbound, mut outgoing) = mpsc::unbounded_channel();
    let seat = shared.table().sit(outbound.clone());
    let _ = outbound.send(protocol::startup(
        &format!("table-{seat}"),
        &shared.player.name,
    ));
    loop {
        tokio::select! {
            incoming = stream.next() => match incoming {
                Some(Ok(Message::Text(text))) => {
                    if let Some((name, said)) = protocol::read(&text) {
                        shared.table().hear(seat, name, said);
                        shared.changed.notify_waiters();
                    }
                }
                Some(Ok(Message::Close(_)) | Err(_)) | None => break,
                Some(Ok(_)) => {}
            },
            Some(text) = outgoing.recv() => {
                if sink.send(Message::Text(text.into())).await.is_err() {
                    break;
                }
            }
        }
    }
    shared.table().leave(seat);
    shared.changed.notify_waiters();
}

async fn answer_requests(seat: &UnixListener, shared: &Arc<Shared>) -> io::Result<()> {
    loop {
        let (stream, _) = seat.accept().await?;
        tokio::spawn(answer_request(Arc::clone(shared), stream));
    }
}

async fn answer_request(shared: Arc<Shared>, stream: UnixStream) {
    let (reader, mut writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();
    let Ok(Some(line)) = lines.next_line().await else {
        return;
    };
    let closing = matches!(serde_json::from_str(&line), Ok(Request::Close));
    let answer = tokio::select! {
        answer = answer_to(&shared, &line) => answer,
        _ = lines.next_line() => return,
    };
    let mut text = serde_json::to_string(&answer).unwrap_or_default();
    text.push('\n');
    let _ = writer.write_all(text.as_bytes()).await;
    if closing {
        shared.closed.notify_waiters();
    }
}

async fn answer_to(shared: &Shared, line: &str) -> Answer {
    match serde_json::from_str(line) {
        Ok(Request::Act {
            game,
            name,
            data,
            wait,
        }) => act(shared, &Move { game, name, data }, wait).await,
        Ok(Request::Next { wait }) => {
            let news = next_news(shared, wait).await;
            Answer::done(news.unwrap_or_else(|| NOTHING_YET.to_owned()))
        }
        Ok(Request::Status) => Answer::done(shared.table().status()),
        Ok(Request::Spoken) => {
            shared.table().finish_speaking();
            Answer::done("")
        }
        Ok(Request::Close) => Answer::done("The game table is closed."),
        Err(error) => Answer::refused(format!("Unreadable request: {error}")),
    }
}

async fn act(shared: &Shared, wanted: &Move, wait: f64) -> Answer {
    let waiter = Waiter::new(shared);
    let answered = match shared.table().act(wanted) {
        Ok(answered) => answered,
        Err(refusal) => return Answer::refused(refusal),
    };
    let outcome = match timeout(RESULT_WAIT, answered).await {
        Ok(Ok(outcome)) => outcome,
        Ok(Err(_)) => return Answer::refused("The game closed before it answered."),
        Err(_) => return Answer::refused("The game did not answer within 20 seconds."),
    };
    let message = message_of(&outcome);
    if !outcome.success {
        return Answer::refused(format!("The game refused {}: {message}", wanted.name));
    }
    let news = next_news(shared, wait).await;
    drop(waiter);
    let after = news.unwrap_or_else(|| NOTHING_YET.to_owned());
    Answer::done(format!("Done: {} {message}\n\n{after}", wanted.name))
}

fn message_of(outcome: &Outcome) -> &str {
    outcome.message.as_deref().unwrap_or_default()
}

async fn next_news(shared: &Shared, wait: f64) -> Option<String> {
    let _waiter = Waiter::new(shared);
    let deadline = Instant::now() + Duration::try_from_secs_f64(wait).unwrap_or_default();
    loop {
        let changed = shared.changed.notified();
        if let Some(news) = ready_news(shared) {
            return Some(news);
        }
        tokio::select! {
            () = changed => sleep(SETTLE / 4).await,
            () = tokio::time::sleep_until(deadline) => return shared.table().news(),
        }
    }
}

fn ready_news(shared: &Shared) -> Option<String> {
    let mut table = shared.table();
    let over = table.is_empty();
    (over || table.its_turn())
        .then(|| table.news())
        .flatten()
}

async fn push_news(shared: &Arc<Shared>) {
    let mut chatted: Option<Instant> = None;
    loop {
        let changed = shared.changed.notified();
        let recent = chatted.is_some_and(|at| at.elapsed() < BETWEEN_CHATTER);
        let wanted = {
            let table = shared.table();
            table.its_turn() || (table.has_chatter() && !recent)
        };
        if wanted && shared.waiters.load(Ordering::SeqCst) == 0 {
            sleep(SETTLE).await;
            let alone = shared.waiters.load(Ordering::SeqCst) == 0;
            let news = alone.then(|| shared.table().news()).flatten();
            if let Some(news) = news {
                chatted = Some(Instant::now());
                let teller = Arc::clone(shared);
                let told = tokio::task::spawn_blocking(move || (teller.player.tell)(&news));
                if let Err(failure) = told.await {
                    eprintln!("telling the agent about its turn broke: {failure}");
                }
            }
            continue;
        }
        let _ = timeout(BETWEEN_CHATTER, changed).await;
    }
}

async fn empty_for_long(shared: &Shared) {
    let mut since = Instant::now();
    while since.elapsed() < LONGEST_EMPTY {
        sleep(Duration::from_secs(60)).await;
        if !shared.table().is_empty() {
            since = Instant::now();
        }
    }
}
