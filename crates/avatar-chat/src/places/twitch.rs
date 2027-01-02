use futures_util::{SinkExt, StreamExt};
use tokio::sync::mpsc::UnboundedSender;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;

use super::Failure;
use crate::message::ChatMessage;

const SERVER: &str = "wss://irc-ws.chat.twitch.tv:443";
const GUEST: &str = "justinfan48151";
const SPOKEN: &str = "PRIVMSG";

fn unescaped(value: &str) -> String {
    value.replace("\\s", " ").replace("\\:", ";")
}

fn tag<'a>(tags: &'a str, name: &str) -> Option<&'a str> {
    tags.split(';')
        .filter_map(|pair| pair.split_once('='))
        .find(|(key, value)| *key == name && !value.is_empty())
        .map(|(_, value)| value)
}

fn read(line: &str) -> Option<ChatMessage> {
    let (tags, rest) = line.strip_prefix('@')?.split_once(' ')?;
    let (sender, said) = rest.split_once(&format!(" {SPOKEN} "))?;
    let (_, text) = said.split_once(" :")?;
    let login = sender.trim_start_matches(':').split('!').next()?;
    let text = text
        .strip_prefix("\u{1}ACTION ")
        .map_or(text, |action| action.trim_end_matches('\u{1}'));
    Some(ChatMessage {
        from: tag(tags, "display-name").map_or_else(|| login.to_owned(), unescaped),
        text: text.to_owned(),
        paid: tag(tags, "bits").map(|bits| format!("{bits} bits")),
        first: tag(tags, "first-msg") == Some("1"),
        moderator: tag(tags, "mod") == Some("1"),
    })
}

pub(crate) async fn follow(
    channel: &str,
    heard: &UnboundedSender<ChatMessage>,
) -> Result<(), Failure> {
    let (mut socket, _) = connect_async(SERVER).await?;
    let greeting = [
        "CAP REQ :twitch.tv/tags twitch.tv/commands".to_owned(),
        "PASS SCHMOOPIIE".to_owned(),
        format!("NICK {GUEST}"),
        format!("JOIN #{channel}"),
    ];
    for line in greeting {
        socket.send(Message::text(line)).await?;
    }
    while let Some(frame) = socket.next().await {
        let Message::Text(text) = frame? else {
            continue;
        };
        for line in text.lines() {
            if let Some(server) = line.strip_prefix("PING") {
                socket.send(Message::text(format!("PONG{server}"))).await?;
            } else if let Some(message) = read(line) {
                heard.send(message)?;
            }
        }
    }
    Ok(())
}
