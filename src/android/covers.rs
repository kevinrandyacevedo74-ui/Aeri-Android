//! Private download artwork, separate from the evictable thumbnail cache.
use std::{io::Read, path::{Path, PathBuf}};

pub const LIMIT: usize = 4 * 1024 * 1024;

pub fn path(root: &Path, id: &str) -> Option<PathBuf> {
    if id.is_empty() || id.len() > 120 { return None; }
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut name = String::with_capacity(id.len() * 2);
    for b in id.bytes() {
        name.push(HEX[(b >> 4) as usize] as char);
        name.push(HEX[(b & 15) as usize] as char);
    }
    Some(root.join("download-covers").join(name))
}

pub fn supported(b: &[u8]) -> bool {
    b.len() <= LIMIT && ((b.starts_with(&[0xff, 0xd8, 0xff]) && b.ends_with(&[0xff, 0xd9]))
        || (b.starts_with(b"\x89PNG\r\n\x1a\n") && b.ends_with(b"IEND\xaeB\x60\x82"))
        || (b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP")
            && b.get(4..8).is_some_and(|s| u32::from_le_bytes(s.try_into().unwrap()) as usize == b.len()-8)))
}

pub fn read(file: &Path) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    std::fs::File::open(file).ok()?.take(LIMIT as u64 + 1).read_to_end(&mut bytes).ok()?;
    supported(&bytes).then_some(bytes)
}

/// Old installs may have cached only a player, list or backdrop image. Start
/// with the notification size, then try the other sizes used by the player.
pub fn cached<T>(url: &str, mut decode: impl FnMut(&str) -> Option<T>) -> Option<T> {
    if let Some(value) = decode(url) {
        return Some(value);
    }
    for px in [720, 960, 1200, 360, 240, 180, 128, 120, 60] {
        let uri = crate::model::sized(url, px);
        if uri == url {
            // This host does not support size parameters.
            break;
        }
        if let Some(value) = decode(&uri) {
            return Some(value);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previous_cover_paths_are_preserved() {
        let root = Path::new("data");
        for id in ["-A_z0", "a/b", "Música 🎶"] {
            let name: String = id.bytes().map(|b| format!("{b:02x}")).collect();
            assert_eq!(path(root, id).unwrap(), root.join("download-covers").join(name));
        }
    }

    #[test]
    fn cache_falls_back_to_player_and_list_sizes_without_repeating_static_urls() {
        let url = "https://lh3.googleusercontent.com/a=w544-h544-l90-rj";
        for size in [544, 720, 960, 1200, 360, 240, 180, 128, 120, 60] {
            let saved = crate::model::sized(url, size);
            assert_eq!(cached(url, |uri| (uri == saved).then_some(size)), Some(size));
        }
        let mut reads = 0;
        assert_eq!(cached("file", |_| { reads += 1; None::<u32> }), None);
        assert_eq!(reads, 1);
    }

    #[test]
    fn artwork_survives_thumbnail_eviction_and_rejects_partial_images() {
        let root = std::env::temp_dir().join(format!("aeri-covers-{}", std::process::id()));
        let file = path(&root, "../a/b").unwrap();
        assert_eq!(file.parent().unwrap(), root.join("download-covers"));
        assert_ne!(file, path(&root, "ab").unwrap());
        let picture = include_bytes!("../../assets/icon/icon.png");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, picture).unwrap();
        assert_eq!(read(&file).as_deref(), Some(picture.as_slice()));
        std::fs::write(&file, &picture[..20]).unwrap();
        assert!(read(&file).is_none());
        assert!(!supported(b"<html>Error</html>"));
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(root.join("download-covers")).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}
