use std::ops;

use num_traits::Float;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec2<T> {
    pub x: T,
    pub y: T,
}

impl<T: Float> Vec2<T> {
    pub fn new(x: T, y: T) -> Self {
        Vec2 { x, y }
    }
}

pub struct Mat2<T> {
    m: [[T; 2]; 2],
}

impl<T: Float> Mat2<T> {
    pub fn identity() -> Self {
        Mat2 {
            m: [[T::one(), T::zero()], [T::zero(), T::one()]],
        }
    }

    pub fn zero() -> Self {
        Mat2 {
            m: [[T::zero(), T::zero()], [T::zero(), T::zero()]],
        }
    }

    pub fn transpose(&self) -> Self {
        Mat2 {
            m: [[self.m[0][0], self.m[1][0]], [self.m[0][1], self.m[1][1]]],
        }
    }

    pub fn determinant(&self) -> T {
        self.m[0][0] * self.m[1][1] - self.m[0][1] * self.m[1][0]
    }

    pub fn inverse(&self) -> Option<Self> {
        let det = self.determinant();
        if det.abs() <= Float::epsilon() {
            return None;
        }
        Some(Mat2 {
            m: [
                [self.m[1][1] / det, -self.m[0][1] / det],
                [-self.m[1][0] / det, self.m[0][0] / det],
            ],
        })
    }
}

impl<T: Float> ops::Add for Mat2<T> {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Mat2 {
            m: [
                [self.m[0][0] + other.m[0][0], self.m[0][1] + other.m[0][1]],
                [self.m[1][0] + other.m[1][0], self.m[1][1] + other.m[1][1]],
            ],
        }
    }
}

impl<T: Float> ops::Mul for Mat2<T> {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        Mat2 {
            m: [
                [
                    self.m[0][0] * other.m[0][0] + self.m[0][1] * other.m[1][0],
                    self.m[0][0] * other.m[0][1] + self.m[0][1] * other.m[1][1],
                ],
                [
                    self.m[1][0] * other.m[0][0] + self.m[1][1] * other.m[1][0],
                    self.m[1][0] * other.m[0][1] + self.m[1][1] * other.m[1][1],
                ],
            ],
        }
    }
}

impl<T: Float> ops::Mul<Vec2<T>> for Mat2<T> {
    type Output = Vec2<T>;

    fn mul(self, vec: Vec2<T>) -> Vec2<T> {
        Vec2 {
            x: self.m[0][0] * vec.x + self.m[0][1] * vec.y,
            y: self.m[1][0] * vec.x + self.m[1][1] * vec.y,
        }
    }
}

impl<T: Float> ops::Mul<T> for Mat2<T> {
    type Output = Self;

    fn mul(self, scalar: T) -> Self {
        Mat2 {
            m: [
                [self.m[0][0] * scalar, self.m[0][1] * scalar],
                [self.m[1][0] * scalar, self.m[1][1] * scalar],
            ],
        }
    }
}
