//! The download index stores a small private reference for each SAF document.
//! The only lasting audio file is the one in the selected document tree.
use std::{fs::{self, File}, io::{self, Read}, os::fd::FromRawFd, path::{Path, PathBuf}, sync::Mutex};

static LABEL: Mutex<Option<String>> = Mutex::new(None);

pub fn label() -> String {
    let mut label = LABEL.lock().unwrap();
    label.get_or_insert_with(|| super::call("music-label", "").unwrap_or_default()).clone()
}

pub fn refresh() {
    *LABEL.lock().unwrap() = None;
    super::wake();
}

pub fn choose() {
    std::thread::spawn(|| {
        let _ = super::call("music-choose", "");
        refresh();
    });
}

pub fn directory() -> PathBuf {
    super::data_dir().join("music-refs")
}

pub fn managed(path: &Path) -> bool {
    path.starts_with(directory())
}

fn uri(path: &Path) -> io::Result<String> {
    let value = fs::read_to_string(path)?;
    if !value.starts_with("content://") {
        return Err(io::Error::from(io::ErrorKind::InvalidData));
    }
    Ok(value)
}

pub fn browse(path: Option<&Path>) {
    super::send("music-browse", &path.and_then(|p| uri(p).ok()).unwrap_or_default());
}

pub fn exists(path: &Path) -> bool {
    uri(path).ok().and_then(|id| super::call("music-exists", &id).ok()).as_deref() == Some("1")
}

pub fn store(part: &Path, path: &Path) -> anyhow::Result<()> {
    let document = super::call("music-store", &part.to_string_lossy())?;
    anyhow::ensure!(document.starts_with("content://"), "invalid document URI");
    // Commit the reference only once the provider has closed the full file.
    let result = fs::write(part, &document).and_then(|_| fs::rename(part, path));
    if result.is_err() {
        let _ = super::call("music-delete", &document);
    }
    Ok(result?)
}

pub fn open(path: &Path) -> io::Result<File> {
    let fd: i32 = super::call("music-open", &uri(path)?).map_err(io::Error::other)?
        .parse().map_err(io::Error::other)?;
    if fd < 0 { return Err(io::Error::from(io::ErrorKind::InvalidInput)); }
    // SAF transfers ownership via ParcelFileDescriptor.detachFd().
    Ok(unsafe { File::from_raw_fd(fd) })
}

pub fn read(path: &Path) -> io::Result<Vec<u8>> {
    if !managed(path) { return fs::read(path); }
    let mut file = open(path)?;
    // Many providers expose a regular file. Avoid growing the buffer
    // repeatedly, but never trust an unbounded length from a provider.
    let size = file.metadata().map_or(0, |m| m.len().min(16 * 1024 * 1024) as usize);
    let mut audio = Vec::with_capacity(size);
    file.read_to_end(&mut audio)?;
    Ok(audio)
}

pub fn remove(path: &Path) -> anyhow::Result<()> {
    super::call("music-delete", &uri(path)?)?;
    Ok(())
}
