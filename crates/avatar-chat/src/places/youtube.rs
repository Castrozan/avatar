use std::time::Duration;

use regex::Regex;
use reqwest::Client;
use reqwest::header::COOKIE;
use serde_json::{Value, json};
use tokio::sync::mpsc::UnboundedSender;
use tokio::time::sleep;

use super::{self as places, Failure};
use crate::message::ChatMessage;

const SITE: &str = "https://www.youtube.com";
const CONSENT: &str = "SOCS=CAI";
const SHORTEST_PAUSE: u64 = 1_000;
const LONGEST_PAUSE: u64 = 8_000;
const USUAL_PAUSE: u64 = 3_000;
const CHAT_START: &str =
    r#""liveChatRenderer":\{"continuations":\[\{"\w+":\{"continuation":"([^"]+)""#;
const NOT_LIVE: &str = "that YouTube video has no open live chat";

struct Chat {
    client: Client,
    version: String,
    continuation: String,
}

async fn page(client: &Client, address: &str) -> Result<String, Failure> {
    let answer = client.get(address).header(COOKIE, CONSENT).send().await?;
    Ok(answer.error_for_status()?.text().await?)
}

fn found(pattern: &str, text: &str) -> Option<String> {
    let captures = Regex::new(pattern).ok()?.captures(text)?;
    Some(captures[1].to_owned())
}

pub(crate) async fn live_video(channel: &str) -> Result<String, Failure> {
    let client = places::client()?;
    let text = page(&client, &format!("{SITE}/{channel}/live")).await?;
    let pattern = r#"<link rel="canonical" href="https://www\.youtube\.com/watch\?v=([^"]+)""#;
    found(pattern, &text).ok_or_else(|| format!("{channel} is not live on YouTube").into())
}

async fn open(video: &str) -> Result<Chat, Failure> {
    let client = places::client()?;
    let address = format!("{SITE}/watch?v={video}");
    let text = page(&client, &address).await?;
    let version = found(r#""INNERTUBE_CONTEXT_CLIENT_VERSION":"([^"]+)""#, &text);
    let continuation = found(CHAT_START, &text);
    Ok(Chat {
        client,
        version: version.ok_or(NOT_LIVE)?,
        continuation: continuation.ok_or(NOT_LIVE)?,
    })
}

async fn poll(chat: &Chat) -> Result<Value, Failure> {
    let body = json!({
        "context": {"client": {"clientName": "WEB", "clientVersion": chat.version}},
        "continuation": chat.continuation,
    });
    let address = format!("{SITE}/youtubei/v1/live_chat/get_live_chat?prettyPrint=false");
    let answer = chat.client.post(address).json(&body).send().await?;
    Ok(answer.error_for_status()?.json().await?)
}

fn plain(runs: &Value) -> String {
    let piece = |run: &Value| {
        let emoji = &run["emoji"]["shortcuts"][0];
        run["text"].as_str().or(emoji.as_str()).map(str::to_owned)
    };
    let runs = runs.as_array().map(Vec::as_slice).unwrap_or_default();
    runs.iter().filter_map(piece).collect()
}

fn read(action: &Value) -> Option<ChatMessage> {
    let item = &action["addChatItemAction"]["item"];
    let paid = &item["liveChatPaidMessageRenderer"];
    let shown = if paid.is_null() {
        &item["liveChatTextMessageRenderer"]
    } else {
        paid
    };
    let badges = shown["authorBadges"].to_string();
    Some(ChatMessage {
        from: shown["authorName"]["simpleText"].as_str()?.to_owned(),
        text: plain(&shown["message"]["runs"]),
        paid: shown["purchaseAmountText"]["simpleText"]
            .as_str()
            .map(str::to_owned),
        first: false,
        moderator: badges.contains("MODERATOR"),
    })
}

fn next_of(chat: &Value) -> Option<(String, u64)> {
    let continuations = chat["continuations"].as_array()?;
    let next = continuations.first()?.as_object()?.values().next()?;
    let pause = next["timeoutMs"].as_u64().unwrap_or(USUAL_PAUSE);
    let pause = pause.clamp(SHORTEST_PAUSE, LONGEST_PAUSE);
    Some((next["continuation"].as_str()?.to_owned(), pause))
}

pub(crate) async fn follow(
    video: &str,
    heard: &UnboundedSender<ChatMessage>,
) -> Result<(), Failure> {
    let mut chat = open(video).await?;
    let mut caught_up = false;
    loop {
        let answer = poll(&chat).await?;
        let page = &answer["continuationContents"]["liveChatContinuation"];
        let actions = page["actions"].as_array().map(Vec::as_slice);
        if caught_up {
            for message in actions.unwrap_or_default().iter().filter_map(read) {
                heard.send(message)?;
            }
        }
        caught_up = true;
        let Some((continuation, pause)) = next_of(page) else {
            return Ok(());
        };
        chat.continuation = continuation;
        sleep(Duration::from_millis(pause)).await;
    }
}
