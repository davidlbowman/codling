pub struct Row {
    pub cells: Vec<String>,
}

pub fn export(rows: &[Row]) -> String {
    let mut out = String::new();
    for row in rows {
        out.push_str(&format!("{}\n", row.cells.join(","))); //~
    }
    out
}

pub fn wide_rows(rows: &[Row]) -> usize {
    let wide: Vec<&Row> = rows.iter().filter(|row| row.cells.len() > 20).collect(); //~
    wide.len()
}

pub fn header(names: &[&str]) -> String {
    names.iter().map(|name| format!("\"{name}\",")).collect::<String>() //~
}

pub fn widest(rows: &[Row]) -> usize {
    rows.iter().map(|row| row.cells.len()).max().unwrap_or_default()
}
