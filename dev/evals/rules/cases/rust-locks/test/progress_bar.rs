use std::io::{self, Write};
use std::thread;

pub fn hash_all(files: Vec<Vec<u8>>) -> io::Result<u64> {
    let mut out = io::stdout().lock(); //<
    writeln!(out, "hashing {} files", files.len())?;
    let handles: Vec<_> = files
        .into_iter()
        .map(|bytes| {
            thread::spawn(move || {
                println!("{} bytes", bytes.len());
                bytes.iter().map(|byte| u64::from(*byte)).sum::<u64>()
            })
        })
        .collect();
    let mut total = 0;
    for handle in handles {
        total += handle.join().unwrap_or_default(); //~
    }
    writeln!(out, "done")?;
    Ok(total)
}

pub fn report(names: &[&str]) -> io::Result<()> {
    let mut out = io::stdout().lock();
    for name in names {
        writeln!(out, "{name}")?;
    }
    out.flush()
}
