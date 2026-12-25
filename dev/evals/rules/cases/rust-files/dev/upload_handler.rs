// needs: tokio
use std::io;
use std::path::{Path, PathBuf};
use tokio::fs;
use tokio::io::{AsyncRead, AsyncWriteExt, copy};

pub struct Upload<R> {
    pub name: String,
    pub body: R,
}

fn safe_name(name: &str) -> io::Result<&str> {
    let plain = Path::new(name).file_name().and_then(|name| name.to_str());
    plain.filter(|plain| *plain == name).ok_or_else(|| io::ErrorKind::InvalidInput.into())
}

pub async fn receive<R>(mut upload: Upload<R>, folder: &Path) -> io::Result<PathBuf>
where
    R: AsyncRead + Unpin,
{
    let target = folder.join(safe_name(&upload.name)?);
    let mut file = fs::File::create_new(&target).await?; //~
    if let Err(e) = copy(&mut upload.body, &mut file).await { //?
        fs::remove_file(&target).await?; //~
        return Err(e);
    }
    file.flush().await?; //?
    Ok(target)
}

pub fn receipt(path: &Path) -> String {
    format!("saved as {}", path.display())
}
