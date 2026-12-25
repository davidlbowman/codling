use std::fmt;
use std::io::{self, Write};

#[derive(Clone, PartialEq)]
pub struct Matrix<const N: usize>(pub [[f64; N]; N]);

impl<const N: usize> fmt::Display for Matrix<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in &self.0 {
            for value in row {
                write!(f, "{value:8.3}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl<const N: usize> Matrix<N> {
    pub fn trace(&self) -> f64 {
        (0..N).map(|i| dbg!(self.0[i][i])).sum() //~
    }

    pub fn dump(&self) -> io::Result<()> {
        let mut out = io::stdout().lock(); //?
        write!(out, "{self}")?; //~
        out.flush() //?
    }

    pub fn save(&self, out: &mut dyn Write) -> io::Result<()> {
        write!(out, "{self}")
    }
}
