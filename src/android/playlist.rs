//! Index just the open list. Keep field boundaries so a match cannot join
//! the end of a title to the beginning of an artist's name.
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

fn fold(text: &str) -> String {
    text.nfkd().filter(|c| !is_combining_mark(*c)).flat_map(char::to_lowercase).collect()
}

fn compact(text: &str) -> String {
    text.chars().filter(|c| c.is_alphanumeric()).collect()
}

pub struct Query(Vec<String>);

impl Query {
    pub fn new(text: &str) -> Self {
        let folded = fold(text);
        let mut terms: Vec<_> = folded.split(|c: char| !c.is_alphanumeric()).filter(|s| !s.is_empty()).map(str::to_owned).collect();
        // An emoji or a symbol may itself be a title.
        if terms.is_empty() && !text.trim().is_empty() {
            terms.push(folded.trim().to_owned());
        }
        Self(terms)
    }

    pub fn matches(&self, song: &str) -> bool {
        self.0.iter().all(|word| song.contains(word))
    }
}

pub fn index<'a>(fields: impl Iterator<Item = &'a str>) -> String {
    let mut result = String::new();
    for field in fields {
        let text = fold(field);
        result.push_str(&text);
        result.push('\n');
        if text.chars().any(|c| !c.is_alphanumeric()) {
            result.push_str(&compact(&text));
            result.push('\n');
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_across_title_artists_and_album() {
        let song = index(["Te Entiendo (Remix)", "Maisak", "Feid", "Álbum Nº 1"].into_iter());
        assert!(Query::new("  ALBUM   feid  Entie ").matches(&song));
        assert!(Query::new("Remix: MAÍSAK").matches(&song));
        assert!(!Query::new("feid live").matches(&song));
        assert!(!Query::new("maisakfeid").matches(&song));
    }

    #[test]
    fn pasted_text_unicode_and_punctuation() {
        let song = index(["Don’t Stop – Cancio\u{301}n 🎶", "AC/DC", "新曲"].into_iter());
        for query in ["don't stop", "dont", "ACDC", "ac dc", "canción", "🎶", "新曲", ""] {
            assert!(Query::new(query).matches(&song), "{query}");
        }
        assert!(!Query::new("!!!").matches(&song));
    }
}
