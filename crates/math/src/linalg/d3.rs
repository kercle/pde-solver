use std::ops;

use num_traits::Float;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3<T: Float> {
    pub x: T,
    pub y: T,
    pub z: T,
}

impl<T: Float> Vec3<T> {
    pub fn new(x: T, y: T, z: T) -> Self {
        Vec3 { x, y, z }
    }

    pub fn unit_x() -> Self {
        Vec3 {
            x: T::one(),
            y: T::zero(),
            z: T::zero(),
        }
    }

    pub fn unit_y() -> Self {
        Vec3 {
            x: T::zero(),
            y: T::one(),
            z: T::zero(),
        }
    }

    pub fn unit_z() -> Self {
        Vec3 {
            x: T::zero(),
            y: T::zero(),
            z: T::one(),
        }
    }

    pub fn norm_l2(self) -> T {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    pub fn normalize(&mut self) {
        let length = self.norm_l2();

        self.x = self.x / length;
        self.y = self.y / length;
        self.z = self.z / length;
    }

    pub fn unit_vector(self) -> Self {
        let mut vec = self;
        vec.normalize();
        vec
    }

    pub fn cross(self, other: &Self) -> Self {
        Vec3 {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }

    pub fn dot(self, other: Self) -> T {
        self.x * other.x + self.y * other.y + self.z * other.z
    }
}

impl<T: Float> ops::Add for Vec3<T> {
    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        Vec3 {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
        }
    }
}

impl<T: Float> ops::Sub for Vec3<T> {
    type Output = Self;

    fn sub(self, other: Self) -> Self::Output {
        Vec3 {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }
}

impl<T: Float> ops::Mul<T> for Vec3<T> {
    type Output = Self;

    fn mul(self, scalar: T) -> Self::Output {
        Vec3 {
            x: self.x * scalar,
            y: self.y * scalar,
            z: self.z * scalar,
        }
    }
}

pub struct Mat3<T: Float> {
    m: [[T; 3]; 3],
}

impl<T: Float> Mat3<T> {
    pub fn from(data: [[T; 3]; 3]) -> Self {
        Mat3 { m: data }
    }

    pub fn rotation_x(angle: T) -> Self {
        Mat3::from([
            [T::one(), T::zero(), T::zero()],
            [T::zero(), angle.cos(), -angle.sin()],
            [T::zero(), angle.sin(), angle.cos()],
        ])
    }

    pub fn rotation_y(angle: T) -> Self {
        Mat3::from([
            [angle.cos(), T::zero(), angle.sin()],
            [T::zero(), T::one(), T::zero()],
            [-angle.sin(), T::zero(), angle.cos()],
        ])
    }

    pub fn rotation_z(angle: T) -> Self {
        Mat3::from([
            [angle.cos(), -angle.sin(), T::zero()],
            [angle.sin(), angle.cos(), T::zero()],
            [T::zero(), T::zero(), T::one()],
        ])
    }

    pub fn from_axis_angle(axis: &Vec3<T>, angle: T) -> Self {
        let axis = axis.unit_vector();
        let (x, y, z) = (axis.x, axis.y, axis.z);
        let cos = angle.cos();
        let sin = angle.sin();
        let one_minus_cos = T::one() - cos;

        Mat3::from([
            [
                cos + x * x * one_minus_cos,
                x * y * one_minus_cos - z * sin,
                x * z * one_minus_cos + y * sin,
            ],
            [
                y * x * one_minus_cos + z * sin,
                cos + y * y * one_minus_cos,
                y * z * one_minus_cos - x * sin,
            ],
            [
                z * x * one_minus_cos - y * sin,
                z * y * one_minus_cos + x * sin,
                cos + z * z * one_minus_cos,
            ],
        ])
    }
}

impl<T: Float> ops::Mul<Vec3<T>> for Mat3<T> {
    type Output = Vec3<T>;

    fn mul(self, vec: Vec3<T>) -> Vec3<T> {
        Vec3 {
            x: self.m[0][0] * vec.x + self.m[0][1] * vec.y + self.m[0][2] * vec.z,
            y: self.m[1][0] * vec.x + self.m[1][1] * vec.y + self.m[1][2] * vec.z,
            z: self.m[2][0] * vec.x + self.m[2][1] * vec.y + self.m[2][2] * vec.z,
        }
    }
}

impl<T: Float> ops::Mul<Mat3<T>> for Mat3<T> {
    type Output = Self;

    fn mul(self, other: Self) -> Self::Output {
        let mut result = [[T::zero(); 3]; 3];
        for (i, row) in result.iter_mut().enumerate() {
            for (j, entry) in row.iter_mut().enumerate() {
                *entry = self.m[i][0] * other.m[0][j]
                    + self.m[i][1] * other.m[1][j]
                    + self.m[i][2] * other.m[2][j];
            }
        }
        Mat3::from(result)
    }
}
