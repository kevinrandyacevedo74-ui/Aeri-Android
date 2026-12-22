//! Android documents have content URIs. Stage them in a private directory so
//! the existing importers and atomic file writers still work with paths.
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct FileDialog {
    title: String,
    name: String,
    extensions: Vec<String>,
}

impl FileDialog {
    pub fn new() -> Self { Self::default() }
    pub fn set_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }
    pub fn set_file_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
    pub fn add_filter(mut self, _: impl AsRef<str>, extensions: &[&str]) -> Self {
        self.extensions = extensions.iter().map(|s| s.to_string()).collect();
        self
    }
    pub fn set_directory(mut self, path: impl AsRef<Path>) -> Self {
        self.name = path.as_ref().to_string_lossy().into_owned();
        self
    }
    fn request(self, op: &str) -> Option<Vec<PathBuf>> {
        let data = serde_json::json!([self.title, self.name, self.extensions]);
        let paths = super::call(op, &data.to_string()).ok()?;
        serde_json::from_str(&paths).ok()
    }
    pub fn pick_files(self) -> Option<Vec<PathBuf>> { self.request("files") }
    pub fn pick_file(self) -> Option<PathBuf> { self.request("file")?.pop() }
    pub fn save_file(self) -> Option<PathBuf> { self.request("save")?.pop() }
    pub fn pick_folder(self) -> Option<PathBuf> { self.request("folder")?.pop() }
}

pub fn publish(path: &Path) -> std::io::Result<()> {
    super::call("publish", &path.to_string_lossy()).map(|_| ()).map_err(std::io::Error::other)
}
