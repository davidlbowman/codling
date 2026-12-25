use std::fs::File as Output;
use std::io::{self, BufWriter, Write};
use std::path::Path;

pub struct Sale {
    pub day: String,
    pub cents: u64,
}

pub fn write_rows(out: &mut impl Write, sales: &[Sale]) -> io::Result<()> {
    writeln!(out, "day,amount")?;
    for sale in sales {
        writeln!(out, "{},{}.{:02}", sale.day, sale.cents / 100, sale.cents % 100)?;
    }
    out.flush()
}

pub fn export(path: &Path, sales: &[Sale]) -> io::Result<()> {
    let mut out = BufWriter::new(Output::create(path)?); //~
    write_rows(&mut out, sales)
}

pub fn preview(sales: &[Sale]) -> io::Result<String> {
    let mut out = Vec::new();
    write_rows(&mut out, &sales[..sales.len().min(3)])?;
    String::from_utf8(out).map_err(io::Error::other)
}
