use serde::{Deserialize, Serialize};

const MARKED_SHARE: f64 = 0.2;
const PORTUGUESE_LETTERS: &str = "ãõçáéíóúâêô";
const PORTUGUESE_WORDS: &[&str] = &[
    "ainda", "aqui", "bem", "com", "como", "de", "deixa", "ela", "ele", "em", "esse", "essa",
    "este", "eu", "foi", "isso", "lá", "mais", "mas", "meu", "minha", "muito", "na", "nada", "nas",
    "nos", "onde", "para", "pra", "por", "quando", "que", "quem", "sei", "sem", "ser", "sim", "tá",
    "tem", "tenho", "teu", "tu", "tua", "tudo", "uma", "vai", "vamos", "ver", "vou",
];
const ENGLISH_WORDS: &[&str] = &[
    "a", "and", "are", "can", "did", "do", "for", "have", "how", "i", "i'm", "in", "is", "it",
    "it's", "just", "like", "my", "not", "of", "on", "should", "so", "that", "that's", "the",
    "they", "this", "to", "was", "we", "what", "why", "with", "yeah", "you", "your",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    English,
    Portuguese,
}

impl Language {
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Portuguese => "Portuguese",
        }
    }
}

pub(super) fn language_of(text: &str) -> Option<Language> {
    let lowered = text.to_lowercase();
    let words: Vec<&str> = lowered
        .split(|character: char| !character.is_alphanumeric() && character != '\'')
        .filter(|word| !word.is_empty())
        .collect();
    let portuguese = share_of(&words, is_portuguese);
    let english = share_of(&words, |word| ENGLISH_WORDS.contains(&word));
    if portuguese >= MARKED_SHARE && portuguese > english {
        Some(Language::Portuguese)
    } else if english >= MARKED_SHARE && english > portuguese {
        Some(Language::English)
    } else {
        None
    }
}

fn is_portuguese(word: &str) -> bool {
    PORTUGUESE_WORDS.contains(&word)
        || word
            .chars()
            .any(|letter| PORTUGUESE_LETTERS.contains(letter))
}

fn share_of(words: &[&str], is_marked: impl Fn(&str) -> bool) -> f64 {
    let marked = words.iter().filter(|word| is_marked(word)).count();
    let count = |items: usize| f64::from(u32::try_from(items).unwrap_or(u32::MAX));
    count(marked) / count(words.len().max(1))
}
