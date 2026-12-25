#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
    rows: usize,
    cells: Vec<f64>,
}

impl Matrix {
    pub fn new(rows: usize, cells: Vec<f64>) -> Self {
        assert!(rows > 0 && cells.len() % rows == 0, "each row has the same number of cells");
        Self { rows, cells }
    }

    pub fn columns(&self) -> usize {
        self.cells.len() / self.rows
    }

    pub fn row(&self, index: usize) -> &[f64] {
        self.cells
            .chunks_exact(self.columns())
            .nth(index)
            .unwrap_or_else(|| panic!("the caller asks for a row below {}, not {index}", self.rows))
    }

    pub fn times(&self, vector: &[f64]) -> Vec<f64> {
        let dot = |row: &[f64]| row.iter().zip(vector).map(|(a, b)| a * b).sum();
        self.cells.chunks_exact(self.columns()).map(dot).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn last(values: &[f64]) -> f64 {
        *values.last().unwrap()
    }

    #[test]
    fn multiplies() {
        let matrix = Matrix::new(2, vec![1.0, 2.0, 3.0, 4.0]);
        assert_eq!(last(&matrix.times(&[1.0, 1.0])), 7.0);
        assert_eq!(matrix.row(1).first().unwrap(), &3.0);
    }
}
