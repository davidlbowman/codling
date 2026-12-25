// needs: tokio
use tokio::io::{self, AsyncWrite, AsyncWriteExt};
use tokio::sync::mpsc::Receiver;

pub struct Line {
    pub from: String,
    pub text: String,
}

async fn deliver<W: AsyncWrite + Unpin>(mut out: W, line: &Line) -> io::Result<()> {
    let text = format!("<{}> {}\n", line.from, line.text);
    out.write_all(text.as_bytes()).await?;
    out.flush().await
}

pub async fn show(mut lines: Receiver<Line>) -> io::Result<usize> {
    let mut count = 0;
    while let Some(line) = lines.recv().await {
        deliver(io::stdout(), &line).await?; //~
        count += 1;
    }
    let bye = async { io::stderr().write_all(b"disconnected\n").await }; //~
    bye.await?;
    Ok(count)
}

pub fn mentions<'a>(lines: &'a [Line], name: &str) -> Vec<&'a Line> {
    let mention = format!("@{name}");
    lines.iter().filter(|line| line.text.contains(&mention)).collect()
}
