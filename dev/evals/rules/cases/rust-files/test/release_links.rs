// needs: camino, tempfile
use camino::{Utf8Path, Utf8PathBuf};
use std::io::{self, Write as _};
use std::os::unix::fs::symlink as link;
use tempfile::NamedTempFile;

pub struct Release {
    pub version: String,
    pub root: Utf8PathBuf,
}

impl Release {
    pub fn directory(&self) -> Utf8PathBuf {
        self.root.join("releases").join(&self.version)
    }

    pub fn activate(&self) -> io::Result<()> {
        let current = self.root.join("current");
        if current.is_symlink() { //?
            std::fs::remove_file(&current)?; //~
        }
        link(self.directory(), current) //?
    }

    pub fn notes(&self) -> io::Result<String> {
        self.directory().join("NOTES").read_link_utf8().map(Utf8PathBuf::into_string) //?
    }
}

pub fn write_manifest(folder: &Utf8Path, names: &[&str]) -> io::Result<()> {
    let mut manifest = NamedTempFile::new_in(folder)?; //~
    for name in names {
        writeln!(manifest, "{name}")?; //?
    }
    manifest.persist(folder.join("MANIFEST"))?; //~
    Ok(())
}
