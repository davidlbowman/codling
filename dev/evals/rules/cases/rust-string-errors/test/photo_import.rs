// needs: anyhow
use anyhow::{Context, bail};
use std::fs;
use std::path::{Path, PathBuf};

pub struct Photo {
    pub path: PathBuf,
    pub bytes: Vec<u8>,
}

pub fn read(path: &Path) -> anyhow::Result<Photo> { //?
    let bytes = fs::read(path).with_context(|| format!("cannot read {}", path.display()))?;
    if !bytes.starts_with(&[0xff, 0xd8]) {
        bail!("{} is not a JPEG", path.display()); //?
    }
    Ok(Photo { path: path.to_owned(), bytes })
}

pub fn stem(photo: &Photo) -> Result<&str, String> { //~
    let stem = photo.path.file_stem().and_then(|stem| stem.to_str());
    stem.ok_or_else(|| "the name is not UTF-8".to_owned()) //?
}

pub fn import(directory: &Path) -> anyhow::Result<Vec<Photo>> { //?
    let mut photos = Vec::new();
    for entry in fs::read_dir(directory)? {
        photos.push(read(&entry?.path())?);
    }
    Ok(photos)
}
