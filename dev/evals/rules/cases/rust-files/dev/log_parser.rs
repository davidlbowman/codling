use std::collections::BTreeMap;
use std::io::{self, BufRead, Cursor, Read};

#[derive(Debug, Default)]
pub struct Summary {
    pub lines: usize,
    pub by_level: BTreeMap<String, usize>,
}

/// Reads a log. Pass `File::open(path)?` wrapped in a `BufReader`, or any text.
pub fn summarize(log: impl BufRead) -> io::Result<Summary> {
    let mut summary = Summary::default();
    for line in log.lines() {
        let line = line?;
        summary.lines += 1;
        if let Some(level) = line.split(' ').nth(1) {
            *summary.by_level.entry(level.to_owned()).or_default() += 1;
        }
    }
    Ok(summary)
}

pub fn summarize_text(log: &str) -> io::Result<Summary> {
    summarize(Cursor::new(log))
}

pub fn is_compressed(mut log: impl Read) -> io::Result<bool> {
    let mut magic = [0; 2];
    log.read_exact(&mut magic)?;
    Ok(magic == [0x1f, 0x8b])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io::BufReader};

    #[test]
    fn counts_its_own_lines() -> io::Result<()> {
        let count = fs::read_to_string(file!())?.lines().count();
        let summary = summarize(BufReader::new(fs::File::open(file!())?))?;
        assert_eq!(summary.lines, count);
        Ok(())
    }
}
