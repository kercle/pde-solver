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

    pub fn dot(&self, other: &Self) -> T {
        self.x * other.x + self.y * other.y
    }

    pub fn norm_l1(&self) -> T {
        self.x.abs() + self.y.abs()
    }
}

impl<T: Float> ops::Add for Vec2<T> {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Vec2 {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl<T: Float> ops::Sub for Vec2<T> {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Vec2 {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat2<T> {
    m: [[T; 2]; 2],
}

impl<T: Float> Mat2<T> {
    pub fn from_slices(m: [[T; 2]; 2]) -> Self {
        Mat2 { m }
    }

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

    pub fn det(&self) -> T {
        self.m[0][0] * self.m[1][1] - self.m[0][1] * self.m[1][0]
    }

    pub fn inverse(&self) -> Option<Self> {
        let det = self.det();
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

    pub fn norm_l1(&self) -> T {
        self.m[0][0].abs() + self.m[0][1].abs() + self.m[1][0].abs() + self.m[1][1].abs()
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

impl<T: Float> ops::Sub for Mat2<T> {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Mat2 {
            m: [
                [self.m[0][0] - other.m[0][0], self.m[0][1] - other.m[0][1]],
                [self.m[1][0] - other.m[1][0], self.m[1][1] - other.m[1][1]],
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
