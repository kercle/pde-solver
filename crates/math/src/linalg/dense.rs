use num_traits::Float;
use std::ops::{self, AddAssign, SubAssign};

use crate::linalg::VecN;

#[derive(Debug, Clone, PartialEq)]
pub struct MatDense<T: Float> {
    rows: usize,
    cols: usize,
    entries: Vec<T>,
}

impl<T: Float> MatDense<T> {
    pub fn new(rows: usize, cols: usize) -> Self {
        MatDense {
            rows,
            cols,
            entries: vec![T::zero(); rows * cols],
        }
    }

    pub fn from_slice(data: &[Vec<T>]) -> Self {
        let rows = data.len();
        let cols = if rows > 0 { data[0].len() } else { 0 };
        let mut entries = vec![T::zero(); rows * cols];

        for (r, row) in data.iter().enumerate() {
            for (c, &value) in row.iter().enumerate() {
                if r < rows && c < cols {
                    entries[r * cols + c] = value;
                }
            }
        }

        MatDense {
            rows,
            cols,
            entries,
        }
    }

    pub fn from_flattened_slice(rows: usize, cols: usize, slice: &[T]) -> Self {
        assert_eq!(
            slice.len(),
            rows * cols,
            "Slice length does not match matrix dimensions"
        );

        MatDense {
            rows,
            cols,
            entries: slice.to_vec(),
        }
    }

    fn index_of(&self, row: usize, col: usize) -> Result<usize, usize> {
        if row >= self.rows() || col >= self.cols() {
            return Err(self.rows() * self.cols());
        }
        Ok(row * self.cols() + col)
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn transpose(&self) -> MatDense<T> {
        let mut transposed = MatDense::new(self.cols, self.rows);
        for row in 0..self.rows {
            for col in 0..self.cols {
                transposed[(col, row)] = self[(row, col)];
            }
        }
        transposed
    }

    pub fn norm_l2(&self) -> T {
        self.entries
            .iter()
            .fold(T::zero(), |acc, &x| acc + x * x)
            .sqrt()
    }
}

impl<T: Float> ops::Index<(usize, usize)> for MatDense<T> {
    type Output = T;

    fn index(&self, (row, col): (usize, usize)) -> &T {
        assert!(
            row < self.rows() && col < self.cols(),
            "Index out of bounds"
        );

        let index = self.index_of(row, col);

        if let Ok(index) = index {
            &self.entries[index]
        } else {
            let index = index.unwrap_err();
            &self.entries[index]
        }
    }
}

impl<T: Float> ops::IndexMut<(usize, usize)> for MatDense<T> {
    fn index_mut(&mut self, (row, col): (usize, usize)) -> &mut T {
        assert!(row < self.rows && col < self.cols, "Index out of bounds");

        let index = self.index_of(row, col);

        if let Ok(index) = index {
            &mut self.entries[index]
        } else {
            panic!("Index out of bounds");
        }
    }
}

impl<T: Float + ops::AddAssign> ops::Mul<&VecN<T>> for &MatDense<T> {
    type Output = VecN<T>;

    fn mul(self, vec: &VecN<T>) -> VecN<T> {
        assert_eq!(
            self.cols,
            vec.dim(),
            "Matrix and vector dimensions do not match"
        );

        let mut result = VecN::zeros(self.rows);
        for row in 0..self.rows {
            for col in 0..self.cols {
                result[row] += self[(row, col)] * vec[col];
            }
        }

        result
    }
}

impl<T: Float + ops::AddAssign> ops::Mul<VecN<T>> for &MatDense<T> {
    type Output = VecN<T>;

    fn mul(self, vec: VecN<T>) -> VecN<T> {
        self * &vec
    }
}

impl<T: Float + AddAssign> ops::Mul<&MatDense<T>> for &MatDense<T> {
    type Output = MatDense<T>;

    fn mul(self, other: &MatDense<T>) -> MatDense<T> {
        assert_eq!(self.cols, other.rows, "Matrix dimensions do not match");

        let mut result = MatDense::new(self.rows, other.cols);

        for row in 0..self.rows {
            for col in 0..other.cols {
                for k in 0..self.cols {
                    result[(row, col)] += self[(row, k)] * other[(k, col)];
                }
            }
        }

        result
    }
}

impl<T: Float + AddAssign + SubAssign> ops::Sub<&MatDense<T>> for &MatDense<T> {
    type Output = MatDense<T>;

    fn sub(self, other: &MatDense<T>) -> MatDense<T> {
        assert_eq!(self.rows, other.rows, "Matrix dimensions do not match");
        assert_eq!(self.cols, other.cols, "Matrix dimensions do not match");

        let mut result = MatDense::new(self.rows, self.cols);

        for row in 0..self.rows {
            for col in 0..self.cols {
                result[(row, col)] = self[(row, col)] - other[(row, col)];
            }
        }

        result
    }
}
