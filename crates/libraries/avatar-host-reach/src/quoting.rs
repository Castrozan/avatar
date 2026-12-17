const SAFE_PUNCTUATION: &str = "@%+=:,./-_";

#[must_use]
pub fn quote(word: &str) -> String {
    if word.is_empty() {
        return "''".to_owned();
    }
    if word.chars().all(is_safe) {
        return word.to_owned();
    }
    format!("'{}'", word.replace('\'', "'\"'\"'"))
}

fn is_safe(character: char) -> bool {
    character.is_ascii_alphanumeric() || SAFE_PUNCTUATION.contains(character)
}

#[must_use]
pub fn join(words: &[String]) -> String {
    words
        .iter()
        .map(|word| quote(word))
        .collect::<Vec<_>>()
        .join(" ")
}
