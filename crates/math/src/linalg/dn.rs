use std::ops;

use num_traits::Float;

#[derive(Debug, Clone, PartialEq)]
pub struct VecN<T> {
    pub data: Vec<T>,
}

impl <T: Float> VecN<T> {
    pub fn zeros(size: usize) -> Self {
        VecN {
            data: vec![T::zero(); size],
        }
    }

    pub fn from_slice(slice: &[T]) -> Self {
        VecN {
            data: slice.to_vec(),
        }
    }

    pub fn dim(&self) -> usize {
        self.data.len()
    }

    pub fn as_slice(&self) -> &[T] {
        &self.data
    }
}

impl<T: Float> ops::Index<usize> for VecN<T> {
    type Output = T;

    fn index<'a>(&'a self, index: usize) -> &'a T {
        assert!(index < self.dim(), "Index out of bounds");
        &self.data[index]
    }
}

impl<T: Float> ops::IndexMut<usize> for VecN<T> {
    fn index_mut<'a>(&'a mut self, index: usize) -> &'a mut T {
        assert!(index < self.dim(), "Index out of bounds");
        &mut self.data[index]
    }
}
