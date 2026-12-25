use std::fmt;
use std::io;
use std::path::Path;

#[derive(Debug)]
pub enum FeedError {
    Read(io::Error),
    NoTitle,
    Item { number: usize, message: String },
}

impl fmt::Display for FeedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(error) => write!(f, "cannot read the feed: {error}"),
            Self::NoTitle => f.write_str("the feed has no title"),
            Self::Item { number, message } => write!(f, "item {number}: {message}"),
        }
    }
}

impl std::error::Error for FeedError {}

pub fn title(path: &Path) -> Result<String, FeedError> {
    let text = std::fs::read_to_string(path).map_err(FeedError::Read)?;
    let start = text.find("<title>").ok_or(FeedError::NoTitle)? + 7;
    let length = text[start..].find("</title>").ok_or(FeedError::NoTitle)?;
    Ok(text[start..start + length].to_owned())
}

pub fn items(text: &str) -> Result<Vec<String>, FeedError> {
    let check = |(number, item): (usize, &str)| match item.trim() {
        "" => Err(FeedError::Item { number, message: "is empty".to_owned() }),
        item => Ok(item.to_owned()),
    };
    text.split("<item>").skip(1).enumerate().map(check).collect()
}
