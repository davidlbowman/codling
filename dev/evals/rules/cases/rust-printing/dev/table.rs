use std::fmt::{self, Write as _};

#[derive(Default)]
pub struct Table {
    rows: Vec<Vec<String>>,
}

impl Table {
    pub fn row<T: ToString>(&mut self, cells: &[T]) -> &mut Self {
        self.rows.push(cells.iter().map(T::to_string).collect());
        self
    }

    fn widths(&self) -> Vec<usize> {
        let columns = self.rows.iter().map(Vec::len).max().unwrap_or(0);
        (0..columns)
            .map(|i| self.rows.iter().filter_map(|row| row.get(i)).map(String::len).max().unwrap_or(0))
            .collect()
    }

    /// Returns the text, so that the caller can `println!` it.
    pub fn print(&self) -> Result<String, fmt::Error> {
        let widths = self.widths();
        let mut text = String::new();
        for row in &self.rows {
            for (cell, width) in row.iter().zip(&widths) {
                write!(text, "{cell:<width$}  ")?;
            }
            writeln!(text)?;
        }
        Ok(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_a_line_per_row() -> fmt::Result {
        let text = Table::default().row(&["a", "b"]).row(&["c", "d"]).print()?;
        println!("{text}");
        assert_eq!(text.lines().count(), 2);
        Ok(())
    }
}
