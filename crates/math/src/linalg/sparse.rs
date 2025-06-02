use num_traits::Float;
use std::ops;

use crate::linalg::VecN;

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

    fn index<'a>(&'a self, (row, col): (usize, usize)) -> &'a T {
        assert!(row < self.rows && col < self.cols, "Index out of bounds");

        if let Ok(index) = self.index_of(row, col) {
            &self.entries[index].2
        } else {
            &self.zero
        }
    }
}

impl<T: Float> ops::IndexMut<(usize, usize)> for MatCoo<T> {
    fn index_mut<'a>(&'a mut self, (row, col): (usize, usize)) -> &'a mut T {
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
