const LISTING_LABEL: &str = "replacements=";
const ARROW: &str = "=>";

#[derive(Debug, Clone, PartialEq, Eq)]
struct Correction {
    heard: Vec<String>,
    meant: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Corrections(Vec<Correction>);

impl Corrections {
    #[must_use]
    pub fn listed_in(listing: &str) -> Self {
        let listing = listing.strip_prefix(LISTING_LABEL).unwrap_or(listing);
        let mut corrections: Vec<_> = listing.lines().filter_map(correction_in).collect();
        corrections.sort_by_key(|correction| std::cmp::Reverse(correction.heard.len()));
        Self(corrections)
    }

    #[must_use]
    pub fn applied_to(&self, text: &str) -> String {
        let words: Vec<&str> = text.split_whitespace().collect();
        let mut corrected = Vec::with_capacity(words.len());
        let mut rest = words.as_slice();
        while let Some((word, following)) = rest.split_first() {
            if let Some((replacement, length)) = self.first_match(rest) {
                corrected.push(replacement);
                rest = &rest[length..];
            } else {
                corrected.push((*word).to_owned());
                rest = following;
            }
        }
        corrected.join(" ")
    }

    fn first_match(&self, words: &[&str]) -> Option<(String, usize)> {
        self.0.iter().find_map(|correction| {
            let length = correction.heard.len();
            let spoken = words.get(..length)?.join(" ");
            let inner = spoken.trim_matches(is_edge);
            let is_heard = inner.to_lowercase() == correction.heard.join(" ");
            is_heard.then(|| (spoken.replacen(inner, &correction.meant, 1), length))
        })
    }
}

fn correction_in(line: &str) -> Option<Correction> {
    let (heard, meant) = line.split_once(ARROW)?;
    let heard: Vec<_> = heard.split_whitespace().map(str::to_lowercase).collect();
    (!heard.is_empty()).then(|| Correction {
        heard,
        meant: meant.trim().to_owned(),
    })
}

fn is_edge(character: char) -> bool {
    !character.is_alphanumeric()
}
