use num_traits::Float;
use std::ops::{self, AddAssign, SubAssign};

use crate::linalg::{VecN, dense::MatDense};

#[derive(Debug, Clone, PartialEq)]
pub struct MatCoo<T: Float> {
    rows: usize,
    cols: usize,
    entries: Vec<(usize, usize, T)>,
    zero: T,
}

impl<T: Float> MatCoo<T> {
    pub fn new(rows: usize, cols: usize) -> Self {
        MatCoo {
            rows,
            cols,
            entries: Vec::new(),
            zero: T::zero(),
        }
    }

    pub fn from_dense_slice(slice: &[Vec<T>]) -> Self {
        let rows = slice.len();
        let cols = if rows > 0 { slice[0].len() } else { 0 };
        let mut entries = Vec::new();

        for (r, row) in slice.iter().enumerate() {
            for (c, &value) in row.iter().enumerate() {
                if value != T::zero() {
                    entries.push((r, c, value));
                }
            }
        }

        entries.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));

        MatCoo {
            rows,
            cols,
            entries,
            zero: T::zero(),
        }
    }

    fn index_of(&self, row: usize, col: usize) -> Result<usize, usize> {
        self.entries.binary_search_by(|&(r, c, _)| {
            if r < row || (r == row && c < col) {
                std::cmp::Ordering::Less
            } else if r > row || (r == row && c > col) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
    }

    pub fn to_dense(&self) -> MatDense<T> {
        let mut entries = vec![self.zero; self.rows * self.cols];

        for (row, col, value) in &self.entries {
            let index = row * self.cols + col;
            entries[index] = *value;
        }

        MatDense::from_flattened_slice(self.rows, self.cols, &entries)
    }

    pub fn iter(&self) -> impl Iterator<Item = &(usize, usize, T)> {
        self.entries.iter()
    }

    pub fn iter_row(&self, row: usize) -> impl Iterator<Item = &(usize, usize, T)> {
        self.entries.iter().filter(move |&&(r, _, _)| r == row)
    }

    pub fn iter_col(&self, col: usize) -> impl Iterator<Item = &(usize, usize, T)> {
        self.entries.iter().filter(move |&&(_, c, _)| c == col)
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn diag(&self) -> VecN<T> {
        let diag_size = self.rows.min(self.cols);
        let mut diag = VecN::zeros(diag_size);
        for (row, col, value) in &self.entries {
            if *row == *col {
                diag[*row] = *value;
            }
        }
        diag
    }

    pub fn transpose(&self) -> MatCoo<T> {
        let mut transposed_entries = Vec::new();

        for (row, col, value) in &self.entries {
            transposed_entries.push((*col, *row, *value));
        }

        transposed_entries.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));

        MatCoo {
            rows: self.cols,
            cols: self.rows,
            entries: transposed_entries,
            zero: self.zero,
        }
    }

    pub fn norm_l2(&self) -> T {
        let mut norm = T::zero();
        for (_, _, value) in &self.entries {
            norm = norm + *value * *value;
        }
        norm.sqrt()
    }

    pub fn sub_matrix(&self, rows: &[usize], cols: &[usize]) -> MatCoo<T> {
        let mut sub_entries = Vec::new();

        for (row, col, value) in &self.entries {
            let new_row = rows.iter().position(|&r| r == *row);
            let new_col = cols.iter().position(|&c| c == *col);

            if let (Some(new_row), Some(new_col)) = (new_row, new_col) {
                assert!(
                    new_row < rows.len() && new_col < cols.len(),
                    "Index out of bounds"
                );

                sub_entries.push((new_row, new_col, *value));
            }
        }

        sub_entries.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));

        MatCoo {
            rows: rows.len(),
            cols: cols.len(),
            entries: sub_entries,
            zero: self.zero,
        }
    }
}

impl<T: Float> ops::Index<(usize, usize)> for MatCoo<T> {
    type Output = T;

    fn index(&self, (row, col): (usize, usize)) -> &T {
        assert!(row < self.rows && col < self.cols, "Index out of bounds");

        if let Ok(index) = self.index_of(row, col) {
            &self.entries[index].2
        } else {
            &self.zero
        }
    }
}

impl<T: Float> ops::IndexMut<(usize, usize)> for MatCoo<T> {
    fn index_mut(&mut self, (row, col): (usize, usize)) -> &mut T {
        assert!(row < self.rows && col < self.cols, "Index out of bounds");

        let index = self.index_of(row, col);

        if let Ok(index) = index {
            &mut self.entries[index].2
        } else {
            let index = index.unwrap_err();
            self.entries.insert(index, (row, col, self.zero));
            &mut self.entries[index].2
        }
    }
}

impl<T: Float> ops::Mul<&VecN<T>> for &MatCoo<T> {
    type Output = VecN<T>;

    fn mul(self, vec: &VecN<T>) -> VecN<T> {
        assert_eq!(
            self.cols,
            vec.dim(),
            "Matrix and vector dimensions do not match"
        );

        let mut result = VecN::zeros(self.rows);
        for (row, col, value) in self.entries.iter() {
            result[*row] = result[*row] + *value * vec.data[*col];
        }
        result
    }
}

impl<T: Float> ops::Mul<VecN<T>> for &MatCoo<T> {
    type Output = VecN<T>;

    fn mul(self, vec: VecN<T>) -> VecN<T> {
        self * &vec
    }
}

impl<T: Float + AddAssign> ops::Mul<&MatCoo<T>> for &MatCoo<T> {
    type Output = MatCoo<T>;

    fn mul(self, other: &MatCoo<T>) -> MatCoo<T> {
        assert_eq!(self.cols, other.rows, "Matrix dimensions do not match");

        let mut result = MatCoo::new(self.rows, other.cols);

        for (row, col, value) in &self.entries {
            for (other_row, other_col, other_value) in &other.entries {
                if *col == *other_row {
                    result[(*row, *other_col)] += *value * *other_value;
                }
            }
        }

        result
    }
}

impl<T: Float + AddAssign + SubAssign> ops::Sub<&MatCoo<T>> for &MatCoo<T> {
    type Output = MatCoo<T>;

    fn sub(self, other: &MatCoo<T>) -> MatCoo<T> {
        assert_eq!(self.rows, other.rows, "Matrix dimensions do not match");
        assert_eq!(self.cols, other.cols, "Matrix dimensions do not match");

        let mut result = MatCoo::new(self.rows, self.cols);

        for (row, col, value) in &self.entries {
            result[(*row, *col)] += *value;
        }

        for (row, col, value) in &other.entries {
            result[(*row, *col)] -= *value;
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mat_coo() {
        let mut mat = MatCoo::<f64>::new(3, 3);
        mat[(0, 0)] = 1.0;
        mat[(1, 1)] = 2.0;
        mat[(2, 1)] = 3.0;

        assert_eq!(mat[(0, 0)], 1.0);
        assert_eq!(mat[(1, 1)], 2.0);
        assert_eq!(mat[(2, 1)], 3.0);
        assert_eq!(mat[(0, 1)], 0.0); // default zero value
    }
}
