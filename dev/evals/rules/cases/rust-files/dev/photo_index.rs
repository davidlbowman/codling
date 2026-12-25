use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};

pub struct Photo {
    pub path: PathBuf,
    pub bytes: u64,
}

fn is_photo(path: &Path) -> bool {
    path.extension()
        .and_then(OsStr::to_str)
        .is_some_and(|extension| ["jpg", "png"].contains(&extension))
}

macro_rules! header {
    ($path:expr, $length:literal) => {{
        let mut start = [0u8; $length];
        let mut photo = ::std::fs::File::open($path)?; //~
        ::std::io::Read::read_exact(&mut photo, &mut start)?; //?
        start
    }};
}

pub fn index(folder: &Path) -> io::Result<Vec<Photo>> {
    let mut photos = Vec::new();
    for entry in folder.read_dir()? { //?
        let path = entry?.path();
        if is_photo(&path) {
            let bytes = path.metadata()?.len(); //?
            photos.push(Photo { path, bytes });
        }
    }
    Ok(photos)
}

pub fn is_png(photo: &Photo) -> io::Result<bool> {
    Ok(header!(&photo.path, 4) == *b"\x89PNG") //?
}
