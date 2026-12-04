use std::fmt::{Debug, Display};

#[derive(Debug, Clone)]
pub struct Matrix<T> {
    m: Vec<T>,
    rows: usize,
    cols: usize,
}

impl<T: Debug> Display for Matrix<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in 0..self.rows {
            for col in 0..self.cols {
                write!(f, "{:?} ", self.m[row*self.rows + col])?;
            }
            writeln!(f)?;
        }
        writeln!(f)
    }
}

impl<T> Matrix<T> {
    pub fn new(m: Vec<T>, rows: usize, cols: usize) -> Self {
        Self { m, rows, cols }
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn from_vec(m: Vec<T>, cols: usize) -> Self {
        let rows = m.len() / cols;
        assert_eq!(m.len(), cols * rows);
        Self { m, rows, cols }
    }

    pub fn get(&self, r: usize, c: usize) -> Option<&T> {
        if r >= self.rows || c >= self.cols {
            None
        } else {
            Some(&self.m[r*self.rows + c])
        }
    }

    pub fn get_mut(&mut self, r: usize, c: usize) -> Option<&mut T> {
        if r >= self.rows || c >= self.cols {
            None
        } else {
            Some(&mut self.m[r*self.rows + c])
        }
    }
}
