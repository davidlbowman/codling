// needs: async-process, open
use async_process::{Command, Stdio};
use std::io;

pub enum Document {
    Text(String),
    Picture(String),
    Link(String),
}

pub fn document(name: &str) -> Document {
    if name.starts_with("https://") {
        Document::Link(name.to_owned())
    } else if name.ends_with(".png") {
        Document::Picture(name.to_owned())
    } else {
        Document::Text(name.to_owned())
    }
}

pub async fn view(document: Document) -> io::Result<()> {
    match document {
        Document::Text(path) => {
            let pager = Command::new("less").arg("-R").arg(path).stdin(Stdio::inherit()).spawn(); //~
            pager?.status().await.map(drop)
        }
        Document::Picture(path) => open::with(path, "feh"), //~
        Document::Link(url) => open::that_detached(url), //~
    }
}
