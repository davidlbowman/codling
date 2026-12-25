// in home
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::PathBuf;

const LIMIT: u64 = 512 * 1024;

pub struct AvatarStore {
    root: PathBuf,
}

impl AvatarStore {
    pub fn new(root: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(&root)?;
        Ok(Self { root })
    }

    pub fn load(&self, user: u64) -> io::Result<Option<Vec<u8>>> {
        let file = match File::open(self.root.join(user.to_string())) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        let mut image = Vec::new();
        file.take(LIMIT).read_to_end(&mut image)?;
        Ok(Some(image))
    }

    pub fn save(&self, user: u64, image: &[u8]) -> io::Result<()> {
        let mut file = File::create(self.root.join(user.to_string()))?;
        file.write_all(image)?;
        file.sync_all()
    }
}
