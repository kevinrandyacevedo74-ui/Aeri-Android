//! Private download artwork, separate from the evictable thumbnail cache.
use std::{io::Read, path::{Path, PathBuf}};

pub const LIMIT: usize = 4 * 1024 * 1024;

pub fn path(root: &Path, id: &str) -> Option<PathBuf> {
    if id.is_empty() || id.len() > 120 { return None; }
    let name: String = id.as_bytes().iter().map(|b| format!("{b:02x}")).collect();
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

#[cfg(test)]
mod tests {
    use super::*;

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
