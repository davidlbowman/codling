use std::collections::BTreeMap;
use std::io;

/// Everything a script can see.
#[derive(Default)]
pub struct Sandbox {
    fs: Fs,
}

#[derive(Default)]
pub struct Fs {
    files: BTreeMap<String, Vec<u8>>,
}

impl Fs {
    pub fn write(&mut self, path: &str, bytes: impl AsRef<[u8]>) {
        self.files.insert(path.to_owned(), bytes.as_ref().to_vec());
    }

    pub fn read_to_string(&self, path: &str) -> io::Result<String> {
        let bytes = self.files.get(path).ok_or(io::ErrorKind::NotFound)?;
        String::from_utf8(bytes.clone()).map_err(io::Error::other)
    }

    pub fn remove_file(&mut self, path: &str) -> bool {
        self.files.remove(path).is_some()
    }
}

impl Sandbox {
    pub fn run(&mut self, line: &str) -> io::Result<String> {
        match line.split_whitespace().collect::<Vec<_>>()[..] {
            ["cat", path] => self.fs.read_to_string(path),
            ["rm", path] => Ok(self.fs.remove_file(path).to_string()),
            ["put", path, text] => {
                self.fs.write(path, text);
                Ok(String::new())
            }
            _ => Err(io::ErrorKind::InvalidInput.into()),
        }
    }
}
