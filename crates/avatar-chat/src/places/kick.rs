use futures_util::{SinkExt, StreamExt};
use reqwest::Client;
use serde_json::{Value, json};
use tokio::sync::mpsc::UnboundedSender;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;

use super::{self as places, Failure};
use crate::message::ChatMessage;

const CHANNELS: &str = "https://kick.com/api/v2/channels";
const REALTIME: &str = "https://web.kick.com/api/v1/realtime";
const HEARTBEAT: &str = "{}";

async fn posted(client: &Client, path: &str, body: &Value) -> Result<Value, Failure> {
    let address = format!("{REALTIME}/{path}");
    let answer = client.post(address).json(body).send().await?;
    Ok(answer.error_for_status()?.json().await?)
}

fn text_named(value: &Value, wanted: &[&str]) -> Option<String> {
    match value {
        Value::Object(fields) => fields
            .iter()
            .find(|(key, held)| wanted.contains(&key.as_str()) && held.is_string())
            .and_then(|(_, held)| held.as_str().map(str::to_owned))
            .or_else(|| fields.values().find_map(|held| text_named(held, wanted))),
        Value::Array(items) => items.iter().find_map(|held| text_named(held, wanted)),
        _ => None,
    }
}

fn guest() -> Result<String, Failure> {
    let bytes = std::fs::File::open("/dev/urandom").and_then(|mut source| {
        let mut bytes = [0_u8; 16];
        std::io::Read::read_exact(&mut source, &mut bytes)?;
        Ok(bytes)
    })?;
    let digits = format!("{:032x}", u128::from_be_bytes(bytes));
    Ok(format!(
        "{}-{}-4{}-a{}-{}",
        &digits[..8],
        &digits[8..12],
        &digits[13..16],
        &digits[17..20],
        &digits[20..]
    ))
}

fn read(push: &Value) -> Option<ChatMessage> {
    let publication = &push["push"]["pub"]["data"];
    let data = &publication["data"];
    let inner: Value = match data.as_str() {
        Some(text) => serde_json::from_str(text).ok()?,
        None if data.is_object() => data.clone(),
        None => publication.clone(),
    };
    let sender = &inner["sender"];
    Some(ChatMessage {
        from: sender["username"].as_str()?.to_owned(),
        text: inner["content"].as_str()?.to_owned(),
        paid: None,
        first: false,
        moderator: sender["identity"].to_string().contains("\"moderator\""),
    })
}

pub(crate) async fn follow(
    channel: &str,
    heard: &UnboundedSender<ChatMessage>,
) -> Result<(), Failure> {
    let client = places::client()?;
    let about = client.get(format!("{CHANNELS}/{channel}")).send().await?;
    let about: Value = about.error_for_status()?.json().await?;
    let room = &about["chatroom"]["id"];
    let identifier = guest()?;
    let wanted = json!({
        "client": {"id": identifier, "type": "web"},
        "capabilities": {"accepted_providers": [
            {"provider": "pusher"}, {"provider": "centrifugo"},
        ]},
    });
    let connection = format!("channels/{}/chat/connection", about["id"]);
    let offered = posted(&client, &connection, &wanted).await?;
    let pass = posted(
        &client,
        "auth/connection",
        &json!({"client_id": identifier}),
    )
    .await?;
    let address = text_named(&offered, &["url", "endpoint", "ws_url"])
        .ok_or_else(|| format!("Kick offered no chat socket: {offered}"))?;
    let token = text_named(&pass, &["token"]).ok_or("Kick gave no guest token")?;
    let (mut socket, _) = connect_async(address).await?;
    let greet = json!({"id": 1, "connect": {"token": token, "name": "js"}});
    socket.send(Message::text(greet.to_string())).await?;
    let join = json!({"id": 2, "subscribe": {"channel": format!("chatrooms.{room}.v2")}});
    socket.send(Message::text(join.to_string())).await?;
    while let Some(frame) = socket.next().await {
        let Message::Text(text) = frame? else {
            continue;
        };
        for line in text.lines() {
            if line.trim() == HEARTBEAT {
                socket.send(Message::text(HEARTBEAT)).await?;
            } else if let Some(message) = serde_json::from_str(line).ok().as_ref().and_then(read) {
                heard.send(message)?;
            }
        }
    }
    Ok(())
}
