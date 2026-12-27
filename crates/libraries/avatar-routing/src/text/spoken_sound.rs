const SPELLED_SOUNDS: [(&str, &str); 12] = [
    ("sch", "S"),
    ("sh", "S"),
    ("tch", "S"),
    ("ch", "S"),
    ("ph", "f"),
    ("th", "t"),
    ("ck", "k"),
    ("qu", "k"),
    ("gh", "g"),
    ("dg", "j"),
    ("lh", "l"),
    ("nh", "n"),
];
const NEARBY_SOUNDS: [(char, char); 17] = [
    ('b', 'p'),
    ('d', 't'),
    ('g', 'k'),
    ('s', 'S'),
    ('S', 'j'),
    ('j', 'g'),
    ('v', 'f'),
    ('v', 'b'),
    ('m', 'n'),
    ('l', 'r'),
    ('S', 'k'),
    ('j', 'd'),
    ('S', 'f'),
    ('S', 't'),
    ('s', 'j'),
    ('s', 'i'),
    ('j', 'i'),
];
const VOWEL_WEIGHT: f64 = 0.35;
const LIQUID_WEIGHT: f64 = 0.5;
const CONSONANT_WEIGHT: f64 = 0.8;
const VOWEL_CHANGE: f64 = 0.2;
const NEARBY_CHANGE: f64 = 0.35;
const DISTANT_CHANGE: f64 = 0.2;
const VOWEL_TO_CONSONANT_CHANGE: f64 = 1.2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpokenSound(Vec<char>);

impl SpokenSound {
    #[must_use]
    pub fn of(folded_word: &str) -> Self {
        let mut single: Vec<char> = folded_word.chars().collect();
        single.dedup();
        let spelled = SPELLED_SOUNDS
            .iter()
            .fold(String::from_iter(single), |word, (letters, sound)| {
                word.replace(letters, sound)
            });
        let letters: Vec<char> = spelled.chars().collect();
        let mut sounds: Vec<char> = letters
            .iter()
            .enumerate()
            .filter_map(|(index, &letter)| sound_of(letter, letters.get(index + 1).copied()))
            .collect();
        sounds.dedup();
        Self(sounds)
    }

    #[must_use]
    pub fn weight(&self) -> f64 {
        self.0.iter().copied().map(weight_of).sum()
    }

    #[must_use]
    pub fn closeness(&self, other: &Self) -> f64 {
        let total = self.weight() + other.weight();
        if total == 0.0 {
            return 0.0;
        }
        1.0 - 2.0 * self.distance(other) / total
    }

    fn distance(&self, other: &Self) -> f64 {
        let first: Vec<f64> = std::iter::once(0.0)
            .chain(other.0.iter().scan(0.0, |reached, &sound| {
                *reached += weight_of(sound);
                Some(*reached)
            }))
            .collect();
        self.0
            .iter()
            .fold(first, |row, &sound| next_row(&row, sound, &other.0))
            .last()
            .copied()
            .unwrap_or_default()
    }
}

fn next_row(row: &[f64], sound: char, others: &[char]) -> Vec<f64> {
    let mut reached = row[0] + weight_of(sound);
    let mut next = vec![reached];
    for (pair, &other) in row.windows(2).zip(others) {
        reached = (reached + weight_of(other))
            .min(pair[1] + weight_of(sound))
            .min(pair[0] + change_of(sound, other));
        next.push(reached);
    }
    next
}

fn sound_of(letter: char, next: Option<char>) -> Option<char> {
    let softens = next.is_some_and(|next| matches!(next, 'e' | 'i' | 'y'));
    match letter {
        'c' if softens => Some('s'),
        'c' | 'q' => Some('k'),
        'g' if softens => Some('j'),
        'x' | 'z' => Some('s'),
        'y' => Some('i'),
        'w' if next.is_some_and(is_vowel) => Some('v'),
        'w' => Some('u'),
        'h' => None,
        _ => Some(letter),
    }
}

fn is_vowel(sound: char) -> bool {
    matches!(sound, 'a' | 'e' | 'i' | 'o' | 'u')
}

fn weight_of(sound: char) -> f64 {
    match sound {
        _ if is_vowel(sound) => VOWEL_WEIGHT,
        'r' | 'l' => LIQUID_WEIGHT,
        _ => CONSONANT_WEIGHT,
    }
}

fn change_of(sound: char, other: char) -> f64 {
    if sound == other {
        return 0.0;
    }
    if NEARBY_SOUNDS.contains(&(sound, other)) || NEARBY_SOUNDS.contains(&(other, sound)) {
        return NEARBY_CHANGE;
    }
    match (is_vowel(sound), is_vowel(other)) {
        (true, true) => VOWEL_CHANGE,
        (false, false) => weight_of(sound).max(weight_of(other)) + DISTANT_CHANGE,
        _ => VOWEL_TO_CONSONANT_CHANGE,
    }
}
