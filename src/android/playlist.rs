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

// The native Editable sends one UTF-16 range with the matching text.
// An empty final field is a real edit. Colons in pasted text are literal.
pub struct Edit {
    pub owner: u64,
    pub selection: (usize, usize),
    pub text: Option<String>,
}

impl Edit {
    pub fn parse(message: &str) -> Option<Self> {
        let mut fields = message.splitn(4, ':');
        let owner = fields.next()?.parse().ok()?;
        let selection = (fields.next()?.parse().ok()?, fields.next()?.parse().ok()?);
        Some(Self { owner, selection, text: Some(fields.next()?.to_owned()) })
    }
}

// The main search shares the native editor with playlists, but has a separate
// mailbox. Only snapshots from this opening of the field may change its text.
#[derive(Default)]
pub struct SearchInput {
    serial: u64,
    open: bool,
    last: Option<Edit>,
    submit: bool,
}

impl SearchInput {
    pub fn attach(&mut self, reset: bool) -> u64 {
        if reset || !self.open {
            self.close();
            self.serial = self.serial.wrapping_add(1);
            self.open = true;
        }
        self.serial
    }

    pub fn close(&mut self) {
        self.open = false;
        self.last = None;
        self.submit = false;
    }

    pub fn receive(&mut self, edit: Edit, submit: bool) -> bool {
        if !self.open || self.serial != edit.owner || self.submit { return false; }
        self.last = Some(edit);
        self.submit = submit;
        true
    }

    pub fn apply(&mut self, query: &mut String) -> (bool, Option<(usize, usize)>, bool) {
        let Some(edit) = self.last.as_mut() else { return (false, None, false) };
        let changed = if let Some(text) = edit.text.take() && text != *query {
            *query = text;
            true
        } else { false };
        let range = edit.selection;
        let submit = self.submit;
        if submit { self.close(); }
        (changed, Some(range), submit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delete_keeps_cursor_text_and_matches_together() {
        let songs = [index(["Sol"].into_iter()), index(["Son"].into_iter()), index(["Mar"].into_iter())];
        for (text, count) in [("So:🎵", 2), ("Sol", 1), ("So", 2), ("", 3)] {
            let n = text.encode_utf16().count();
            let edit = Edit::parse(&format!("42:{n}:{n}:{text}")).unwrap();
            assert_eq!(edit.owner, 42);
            assert_eq!(edit.selection, (n,n));
            let actual = edit.text.unwrap();
            assert_eq!(actual, text);
            let q = Query::new(&actual);
            assert_eq!(songs.iter().filter(|s| q.matches(s)).count(), count);
        }
        assert!(Edit::parse("42:1:1").is_none());
    }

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
