use num_traits::Float;
use std::ops;

use crate::linalg::VecN;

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

impl<T: Float> ops::Mul<T> for MatCoo<T> {
    type Output = Self;

    fn mul(mut self, scalar: T) -> Self {
        for (_, _, value) in &mut self.entries {
            *value = *value * scalar;
        }
        self
    }
}

impl<T: Float> ops::Mul<VecN<T>> for MatCoo<T> {
    type Output = VecN<T>;

    fn mul(self, vec: VecN<T>) -> VecN<T> {
        assert_eq!(self.cols, vec.dim(), "Matrix and vector dimensions do not match");

        let mut result = VecN::zeros(self.rows);
        for (row, col, value) in self.entries {
            result[row] = result[row] + value * vec.data[col];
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
