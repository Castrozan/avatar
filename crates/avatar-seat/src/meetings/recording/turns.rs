use std::collections::BTreeSet;

use super::words::normalized_words;

const CHANGE_AFTER_SENTENCE: i32 = 0;
const CHANGE_WITHIN_SENTENCE: i32 = 3;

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

fn best_arrivals(scores: &[i32], cost: i32) -> (Vec<i32>, Vec<usize>) {
    let leader = leader(scores);
    let changed = (scores[leader] - cost, leader);
    let stayed = scores.iter().enumerate();
    stayed
        .map(|(speaker, score)| (*score, speaker))
        .map(|stay| if changed.0 > stay.0 { changed } else { stay })
        .unzip()
}

fn walked_back(arrivals: &[Vec<usize>], last: usize) -> Vec<usize> {
    let mut path = vec![last];
    for came_from in arrivals.iter().rev() {
        path.push(came_from[path[path.len() - 1]]);
    }
    path.reverse();
    path
}

fn step(
    scores: &[i32],
    (previous, token): (&str, &str),
    speakers: &[BTreeSet<String>],
) -> (Vec<i32>, Vec<usize>) {
    let (kept, came_from) = best_arrivals(scores, change_cost(previous));
    let heard = heard_from(token, speakers);
    let scores = kept.iter().zip(heard).map(|(kept, now)| kept + now);
    (scores.collect(), came_from)
}

fn speakers_along(tokens: &[&str], speakers: &[BTreeSet<String>]) -> Vec<usize> {
    let mut scores = heard_from(tokens[0], speakers);
    let mut arrivals = Vec::new();
    for pair in tokens.windows(2) {
        let (reached, came_from) = step(&scores, (pair[0], pair[1]), speakers);
        scores = reached;
        arrivals.push(came_from);
    }
    walked_back(&arrivals, leader(&scores))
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
