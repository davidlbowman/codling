use std::path::PathBuf;

#[cfg(windows)]
mod imp {
    use std::path::PathBuf;

    pub(super) fn data() -> Option<PathBuf> {
        std::env::var_os("APPDATA").map(PathBuf::from)
    }
}

#[cfg(not(windows))]
mod imp {
    #![cfg_attr(target_os = "macos", allow(unused_imports), deny(unused_mut))] //~

    use std::path::PathBuf;

    pub(super) fn data() -> Option<PathBuf> {
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
    }
}

pub fn data_directory(app: &str) -> Option<PathBuf> {
    #[allow(unused_mut)] //?
    let mut directory = imp::data()?.join(app);
    #[cfg(target_os = "macos")]
    directory.push("Data");
    Some(directory)
}

#[allow(clippy::unnecessary_wraps)] //~
pub fn temporary_directory() -> Option<PathBuf> {
    Some(std::env::temp_dir())
}
