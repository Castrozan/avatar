use std::time::Duration;

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::time::{Instant, sleep, sleep_until};

use crate::choice::{Batch, choose};
use crate::message::ChatMessage;
use crate::place::Place;
use crate::places::{Failure, kick, twitch, youtube};

const FIRST_RETRY: Duration = Duration::from_secs(2);
const LONGEST_RETRY: Duration = Duration::from_secs(60);
const STEADY: Duration = Duration::from_secs(60);
const MOST_KEPT: usize = 500;

pub struct Watching {
    pub place: Place,
    pub called: Vec<String>,
    pub every: Duration,
    pub most: usize,
}

async fn follow(place: &Place, heard: &UnboundedSender<ChatMessage>) -> Result<(), Failure> {
    match place {
        Place::Twitch(channel) => twitch::follow(channel, heard).await,
        Place::Kick(channel) => kick::follow(channel, heard).await,
        Place::YouTubeVideo(video) => youtube::follow(video, heard).await,
        Place::YouTubeChannel(channel) => {
            let video = youtube::live_video(channel).await?;
            youtube::follow(&video, heard).await
        }
    }
}

async fn keep_following(place: &Place, heard: &UnboundedSender<ChatMessage>) -> Failure {
    let mut connected_before = false;
    let mut pause = FIRST_RETRY;
    loop {
        let begun = Instant::now();
        let ended = follow(place, heard).await;
        let steady = begun.elapsed() > STEADY;
        connected_before |= steady || ended.is_ok();
        match ended {
            Err(failure) if !connected_before => return failure,
            Ok(()) if matches!(place, Place::YouTubeVideo(_)) => return "the chat ended".into(),
            _ => {}
        }
        pause = if steady { FIRST_RETRY } else { (pause * 2).min(LONGEST_RETRY) };
        sleep(pause).await;
    }
}

async fn tell_batches(
    watching: &Watching,
    mut incoming: UnboundedReceiver<ChatMessage>,
    mut tell: impl FnMut(&Batch),
) {
    let place = watching.place.to_string();
    let mut heard: Vec<ChatMessage> = Vec::new();
    let mut due = Instant::now() + watching.every;
    loop {
        tokio::select! {
            message = incoming.recv() => match message {
                Some(message) if heard.len() < MOST_KEPT => heard.push(message),
                Some(_) => {}
                None => return,
            },
            () = sleep_until(due) => {
                let batch = choose(&place, std::mem::take(&mut heard), &watching.called, watching.most);
                if !batch.messages.is_empty() {
                    tell(&batch);
                }
                due = Instant::now() + watching.every;
            }
        }
    }
}

pub async fn watch(watching: &Watching, tell: impl FnMut(&Batch)) -> Failure {
    let (heard, incoming) = unbounded_channel();
    tokio::select! {
        failure = keep_following(&watching.place, &heard) => failure,
        () = tell_batches(watching, incoming, tell) => "the chat ended".into(),
    }
}
