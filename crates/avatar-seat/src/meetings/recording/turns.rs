use std::collections::BTreeSet;

use super::attribution::normalized_words;

const CHANGE_AFTER_SENTENCE: i32 = 2;
const CHANGE_WITHIN_SENTENCE: i32 = 3;

struct Step {
    scores: Vec<i32>,
    came_from: Vec<usize>,
}

fn change_cost(previous: &str) -> i32 {
    if previous.ends_with(['.', '?', '!', '…']) {
        CHANGE_AFTER_SENTENCE
    } else {
        CHANGE_WITHIN_SENTENCE
    }
}

fn captioned(token: &str, caption_words: &BTreeSet<String>) -> i32 {
    i32::from(!normalized_words(token).is_disjoint(caption_words))
}

fn heard_from(token: &str, speakers: &[BTreeSet<String>]) -> Vec<i32> {
    let speakers = speakers.iter();
    speakers.map(|words| captioned(token, words)).collect()
}

fn leader(scores: &[i32]) -> usize {
    let ranked = (0..scores.len()).rev();
    ranked.max_by_key(|speaker| scores[*speaker]).unwrap_or(0)
}

fn advance(scores: &[i32], cost: i32, heard: &[i32]) -> Step {
    let leader = leader(scores);
    let changed = scores[leader] - cost;
    let from = |speaker: usize| {
        if changed > scores[speaker] {
            leader
        } else {
            speaker
        }
    };
    let came_from: Vec<usize> = (0..scores.len()).map(from).collect();
    let best = scores.iter().map(|stayed| changed.max(*stayed));
    Step {
        scores: best.zip(heard).map(|(best, heard)| best + heard).collect(),
        came_from,
    }
}

fn speakers_along(tokens: &[&str], speakers: &[BTreeSet<String>]) -> Vec<usize> {
    let mut scores = heard_from(tokens[0], speakers);
    let mut steps = Vec::new();
    for pair in tokens.windows(2) {
        let step = advance(
            &scores,
            change_cost(pair[0]),
            &heard_from(pair[1], speakers),
        );
        scores = step.scores;
        steps.push(step.came_from);
    }
    let mut path = vec![leader(&scores)];
    for came_from in steps.iter().rev() {
        path.push(came_from[path[path.len() - 1]]);
    }
    path.reverse();
    path
}

#[must_use]
pub fn split_by_speaker(text: &str, speakers: &[BTreeSet<String>]) -> Vec<String> {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    if tokens.is_empty() || speakers.len() < 2 {
        return vec![text.to_owned()];
    }
    let path = speakers_along(&tokens, speakers);
    let spoken: Vec<(usize, &str)> = path.into_iter().zip(tokens).collect();
    let turns = spoken.chunk_by(|left, right| left.0 == right.0);
    turns.map(joined).collect()
}

fn joined(turn: &[(usize, &str)]) -> String {
    let tokens: Vec<&str> = turn.iter().map(|(_, token)| *token).collect();
    tokens.join(" ")
}
