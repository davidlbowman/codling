// in public
mod dense {
    #[derive(Clone, Debug)]
    pub struct Matrix {
        pub rows: usize,
        cells: Vec<f64>,
    }

    impl Matrix {
        pub fn zeros(rows: usize, columns: usize) -> Self {
            Self { rows, cells: vec![0.0; rows * columns] }
        }

        pub fn get(&self, row: usize, column: usize) -> Option<f64> {
            self.cells.get(row * self.columns() + column).copied()
        }

        fn columns(&self) -> usize {
            self.cells.len().checked_div(self.rows).unwrap_or(0)
        }
    }

    pub fn trace(matrix: &Matrix) -> f64 { //~
        (0..matrix.rows).filter_map(|index| matrix.get(index, index)).sum()
    }
}

pub use dense::Matrix;

pub fn is_traceless(matrix: &Matrix) -> bool {
    dense::trace(matrix).abs() < f64::EPSILON
}
