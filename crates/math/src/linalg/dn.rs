use std::ops;

use num_traits::Float;

#[derive(Debug, Clone, PartialEq)]
pub struct VecN<T> {
    pub data: Vec<T>,
}

impl<T: Float> VecN<T> {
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

    pub fn sub_vector(&self, indices: &[usize]) -> Self {
        let mut result = Vec::with_capacity(indices.len());

        let mut indices = indices.to_vec();
        indices.sort();
        indices.dedup();

        for index in indices {
            assert!(index < self.dim(), "Index out of bounds");

            result.push(self.data[index]);
        }
        VecN::from_slice(&result)
    }

    pub fn dim(&self) -> usize {
        self.data.len()
    }

    pub fn as_slice(&self) -> &[T] {
        &self.data
    }

    pub fn dot(&self, other: &VecN<T>) -> T {
        assert_eq!(
            self.dim(),
            other.dim(),
            "Vectors must have the same dimension"
        );

        let mut result = T::zero();
        for (i, j) in self.data.iter().zip(other.data.iter()) {
            result = result + (*i * *j);
        }

        result
    }

    pub fn norm_l2(&self) -> T {
        self.dot(self).sqrt()
    }

    pub fn norm_l1(&self) -> T {
        let mut result = T::zero();
        for value in &self.data {
            result = result + value.abs();
        }
        result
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

impl<T: Float> ops::Add<&VecN<T>> for &VecN<T> {
    type Output = VecN<T>;

    fn add(self, other: &VecN<T>) -> VecN<T> {
        assert_eq!(
            self.dim(),
            other.dim(),
            "Vectors must have the same dimension"
        );

        let mut result = Vec::with_capacity(self.dim());
        for (i, j) in self.data.iter().zip(other.data.iter()) {
            result.push(*i + *j);
        }

        VecN::from_slice(&result)
    }
}

impl<T: Float> ops::Add<VecN<T>> for &VecN<T> {
    type Output = VecN<T>;

    fn add(self, other: VecN<T>) -> VecN<T> {
        self + &other
    }
}

impl<T: Float> ops::Sub<&VecN<T>> for &VecN<T> {
    type Output = VecN<T>;

    fn sub(self, other: &VecN<T>) -> VecN<T> {
        assert_eq!(
            self.dim(),
            other.dim(),
            "Vectors must have the same dimension"
        );

        let mut result = Vec::with_capacity(self.dim());
        for (i, j) in self.data.iter().zip(other.data.iter()) {
            result.push(*i - *j);
        }

        VecN::from_slice(&result)
    }
}

impl<T: Float> ops::Sub<VecN<T>> for &VecN<T> {
    type Output = VecN<T>;

    fn sub(self, other: VecN<T>) -> VecN<T> {
        self - &other
    }
}

impl<T: Float> ops::Mul<T> for &VecN<T> {
    type Output = VecN<T>;

    fn mul(self, scalar: T) -> VecN<T> {
        let mut result = Vec::with_capacity(self.dim());
        for i in self.data.iter() {
            result.push(*i * scalar);
        }

        VecN::from_slice(&result)
    }
}
