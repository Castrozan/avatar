use std::collections::HashSet;

use serde_json::{Value, json};
use tokio::io::AsyncWriteExt;
use tokio::net::unix::OwnedWriteHalf;

use super::relaying::{audible, next_tick, speech_of};
use super::room::Bridge;
use crate::mixing::Hearing;
use crate::presence::Occupant;

async fn send(output: &mut OwnedWriteHalf, event: &Value) -> Option<()> {
    let mut line = serde_json::to_vec(event).ok()?;
    line.push(b'\n');
    output.write_all(&line).await.ok()
}

fn occupant_event(kind: &str, occupant: &Occupant) -> Value {
    json!({
        "event": kind,
        "user": occupant.id,
        "name": occupant.name,
        "bot": occupant.bot,
    })
}

fn changes(known: &[Occupant], now: &[Occupant]) -> Vec<Value> {
    let before: HashSet<&str> = known.iter().map(|occupant| occupant.id.as_str()).collect();
    let after: HashSet<&str> = now.iter().map(|occupant| occupant.id.as_str()).collect();
    let left = known
        .iter()
        .filter(|occupant| !after.contains(occupant.id.as_str()))
        .map(|occupant| occupant_event("left", occupant));
    let joined = now
        .iter()
        .filter(|occupant| !before.contains(occupant.id.as_str()))
        .map(|occupant| occupant_event("joined", occupant));
    left.chain(joined).collect()
}

pub(super) async fn watch(bridge: &Bridge, bots: bool, output: &mut OwnedWriteHalf) -> Option<()> {
    let hearing = Hearing {
        bots,
        separate: true,
    };
    let mut ticks = bridge.ticks.subscribe();
    let mut crowd = bridge.crowd();
    let mut known: Vec<Occupant> = Vec::new();
    loop {
        let now = crowd.borrow_and_update().clone();
        for event in changes(&known, &now) {
            send(output, &event).await?;
        }
        known = now;
        tokio::select! {
            tick = next_tick(&mut ticks) => {
                let tick = tick?;
                let voices: Vec<Value> = audible(bridge, hearing, &tick)
                    .into_iter()
                    .filter_map(|voice| speech_of(bridge, voice))
                    .collect();
                send(output, &json!({"event": "tick", "voices": voices})).await?;
            }
            changed = crowd.changed() => {
                changed.ok()?;
            }
            () = bridge.left() => {
                return send(output, &json!({"event": "bot_left"})).await;
            }
        }
    }
}
