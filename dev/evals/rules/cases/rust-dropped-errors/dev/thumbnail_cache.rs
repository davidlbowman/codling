use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub struct ThumbnailCache {
    root: PathBuf,
}

impl ThumbnailCache {
    pub fn open(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        let _ = fs::create_dir_all(&root); //~
        Self { root }
    }

    pub fn store(&self, key: &str, png: &[u8]) {
        let target = self.path_for(key);
        fs::write(target, png).ok(); //~
    }

    pub fn load(&self, key: &str) -> io::Result<Vec<u8>> {
        fs::read(self.path_for(key))
    }

    pub fn evict(&self, key: &str) -> io::Result<()> {
        fs::remove_file(self.path_for(key))
    }

    fn path_for(&self, key: &str) -> PathBuf {
        Path::new(&self.root).join(key).with_extension("png")
    }
}
