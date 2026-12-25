// needs: tokio
use tokio::fs::File;
use tokio::io::{self, AsyncBufReadExt, AsyncReadExt, AsyncSeekExt, BufReader};

type Source = File;

pub struct Tail<'a> {
    source: &'a mut Source,
    position: u64,
}

impl<'a> Tail<'a> {
    pub fn new(source: &'a mut Source) -> Self {
        Self { source, position: 0 }
    }

    pub async fn more(&mut self) -> io::Result<String> {
        let mut text = String::new();
        self.source.seek(io::SeekFrom::Start(self.position)).await?; //?
        self.position += self.source.read_to_string(&mut text).await? as u64; //~
        Ok(text)
    }
}

pub async fn first_line(path: String) -> io::Result<String> {
    let open = async move { Source::open(path).await }; //~
    let mut line = String::new();
    BufReader::new(open.await?).read_line(&mut line).await?; //?
    Ok(line)
}

pub async fn count<R: io::AsyncRead + Unpin>(input: R) -> io::Result<usize> {
    let mut lines = BufReader::new(input).lines();
    let mut count = 0;
    while lines.next_line().await?.is_some() {
        count += 1;
    }
    Ok(count)
}
