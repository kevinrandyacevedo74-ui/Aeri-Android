//! Rank only the first batch, once, after merging the two Music responses.
//! Keep ties in service order and never move rows already visible when paging.
use crate::model::Track;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

fn words(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space = false;
    for c in text.nfkd().filter(|c| !is_combining_mark(*c)).flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            if space && !out.is_empty() { out.push(' '); }
            space = false;
            out.push(c);
        } else if !matches!(c, '\'' | '’' | 'ʼ') {
            space = true;
        }
    }
    out
}

// Accept one mistyped or missing letter, or adjacent transposition, in long
// Latin words only. Never guess a short name, track number or version.
fn near(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len().min(b.len()) < 5 || a.len().abs_diff(b.len()) > 1
        || !a.iter().chain(b).all(u8::is_ascii_alphabetic) {
        return false;
    }
    let (a, b) = if a.len() <= b.len() { (a,b) } else { (b,a) };
    let n = a.iter().zip(b).take_while(|(x,y)| x == y).count();
    if a.len() < b.len() { return a[n..] == b[n+1..]; }
    n == a.len() || a[n+1..] == b[n+1..] ||
        (n+1 < a.len() && a[n] == b[n+1] && a[n+1] == b[n] && a[n+2..] == b[n+2..])
}

pub fn rank(tracks: &mut [Track], query: &str) {
    if tracks.len() < 2 { return; }
    let query = words(query);
    if query.is_empty() { return; }
    let terms: Vec<_> = query.split_whitespace().collect();
    let compact = query.replace(' ', "");
    tracks.sort_by_cached_key(|t| {
        let title = words(&t.title);
        if title == query { return 0; }
        let artists = words(&t.artist_line());
        if !title.is_empty() && !artists.is_empty() && t.artists.iter().any(|a| {
            let artist = words(&a.name);
            query.strip_prefix(&title).and_then(|s| s.strip_prefix(' ')) == Some(&artist)
                || query.strip_suffix(&title).and_then(|s| s.strip_suffix(' ')) == Some(&artist)
        }) { return 0; }
        if title.replace(' ', "") == compact || artists == query { return 1; }
        let fields: Vec<_> = title.split_whitespace().chain(artists.split_whitespace()).collect();
        let mut partial = false;
        let mut typo = false;
        for term in &terms {
            if fields.contains(term) { continue; }
            if fields.iter().any(|w| w.starts_with(term)) {
                partial = true;
            } else if !typo && fields.iter().any(|w| near(term, w)) {
                typo = true;
            } else {
                return 5;
            }
        }
        if typo { 4 } else if partial { 3 } else { 2 }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Link;

    fn song(title: &str, artist: &str) -> Track {
        Track {title: title.into(), artists: vec![Link{name:artist.into(), id:None}], ..Default::default()}
    }

    #[test]
    fn title_artist_and_versions() {
        for q in ["MALUMA — Corazon", "  corazón   Maluma ", "mAlu coraZ", "corazno maluma"] {
            let mut tracks = [song("Corazón","Otro"),song("Corazón","Maluma"),song("Sol","Maluma")];
            rank(&mut tracks, q);
            assert_eq!(tracks[0].artist_line(), "Maluma", "{q}");
            assert_eq!(tracks[0].title, "Corazón");
        }
        let mut tracks = [song("Corazón (Remix)", "Maluma"),song("Corazón", "Maluma")];
        rank(&mut tracks, "corazon maluma");
        assert_eq!(tracks[0].title, "Corazón");
        rank(&mut tracks, "maluma remix corazon");
        assert_eq!(tracks[0].title, "Corazón (Remix)");
    }

    #[test]
    fn punctuation_native_scripts_and_ties() {
        for (q,title) in [("dont stop","Don’t Stop"), ("a b c","ABC"), ("春の歌","春の歌"), ("cancio\u{301}n","Canción")] {
            let mut tracks = [song("Otra","A"),song(title,"B"),song(title,"C")];
            rank(&mut tracks, q);
            assert_eq!(tracks.map(|t|t.artist_line()), ["B","C","A"]);
        }
        let mut tracks = [song("🌙","A"),song("⭐","B")];
        rank(&mut tracks, "⭐");
        assert_eq!(tracks[0].title,"🌙");
    }

    #[test]
    fn typo_tolerance_is_bounded() {
        for (a,b) in [("malma","maluma"), ("maluma","malumm"), ("maluma","maluam"), ("maluma","malumaa")] {
            assert!(near(a,b) && near(b,a));
        }
        for (a,b) in [("sol","sal"),("vol21","vol22"),("maluma","mxlumz"),("maluma","malumaxx")] {
            assert!(!near(a,b));
        }
    }
}
