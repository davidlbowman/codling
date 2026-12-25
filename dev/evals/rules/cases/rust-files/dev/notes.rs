use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub struct Notebook {
    folder: PathBuf,
}

impl Notebook {
    pub fn open(folder: impl Into<PathBuf>) -> io::Result<Self> {
        let folder = folder.into();
        fs::create_dir_all(&folder)?; //?
        Ok(Self { folder })
    }

    fn path(&self, title: &str) -> PathBuf {
        let name: String = title.chars().filter(|c| c.is_alphanumeric()).collect();
        self.folder.join(name).with_extension("md")
    }

    pub fn read(&self, title: &str) -> io::Result<String> {
        fs::read_to_string(self.path(title)) //~
    }

    pub fn save(&self, title: &str, body: &str) -> io::Result<()> {
        let path = self.path(title);
        let draft = path.with_extension("tmp");
        fs::write(&draft, body)?; //~
        fs::rename(&draft, &path) //~
    }
}

pub fn title(path: &Path) -> Option<&str> {
    path.file_stem()?.to_str()
}
