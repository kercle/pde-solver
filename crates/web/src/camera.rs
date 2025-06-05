use math::linalg::{Mat3, Mat4, Vec3};

pub trait Camera {
    fn get_model_view_matrix(&self) -> Mat4<f32>;
    fn get_projection_matrix(&self) -> Mat4<f32>;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Projection {
    Perspective,
    Orthographic,
}

#[derive(Debug, Clone, Copy)]
pub struct LookAtTargetCamera {
    target: Vec3<f32>,
    position: Vec3<f32>,
    near: f32,
    far: f32,
    fov: f32,
    width: f32,
    height: f32,
    projection: Projection,
}

impl LookAtTargetCamera {
    pub fn new(
        target: Vec3<f32>,
        position: Vec3<f32>,
        near: f32,
        far: f32,
        fov: f32,
        width: f32,
        height: f32,
    ) -> Self {
        LookAtTargetCamera {
            target,
            position,
            near,
            far,
            fov,
            width,
            height,
            projection: Projection::Perspective,
        }
    }

    pub fn set_position(&mut self, position: Vec3<f32>) {
        self.position = position;
    }

    pub fn get_position(&self) -> Vec3<f32> {
        self.position
    }

    pub fn get_target(&self) -> Vec3<f32> {
        self.target
    }

    pub fn set_width(&mut self, width: f32) {
        self.width = width;
    }

    pub fn set_height(&mut self, height: f32) {
        self.height = height;
    }

    pub fn rotate(&mut self, horizontal_angle: f32, vertical_angle: f32) {
        let target = self.get_target();
        let delta_pos = self.get_position() - target;

        let right = delta_pos.cross(&Vec3::unit_y()).unit_vector();

        let new_delta_pos = Mat3::rotation_y(horizontal_angle)
            * Mat3::from_axis_angle(&right, vertical_angle)
            * delta_pos;

        self.set_position(target + new_delta_pos);
    }

    fn get_perspective_matrix(&self) -> Mat4<f32> {
        let aspect_ratio = self.width / self.height;
        let f = 1.0 / (self.fov * 0.5).tan();
        let range_inv = 1.0 / (self.near - self.far);

        Mat4::from([
            [f / aspect_ratio, 0.0, 0.0, 0.0],
            [0.0, f, 0.0, 0.0],
            [0.0, 0.0, (self.near + self.far) * range_inv, -1.0],
            [0.0, 0.0, self.near * self.far * range_inv * 2.0, 0.0],
        ])
    }

    fn get_orthographic_matrix(&self) -> Mat4<f32> {
        let zoom = 3.0 / (self.position - self.target).norm_l2();

        let left = -self.width / 2.0;
        let right = self.width / 2.0;
        let bottom = -self.height / 2.0;
        let top = self.height / 2.0;

        Mat4::from([
            [zoom / (right - left), 0.0, 0.0, 0.0],
            [0.0, zoom / (top - bottom), 0.0, 0.0],
            [0.0, 0.0, -zoom / (self.far - self.near), 0.0],
            [
                -(right + left) / (right - left),
                -(top + bottom) / (top - bottom),
                -(self.far + self.near) / (self.far - self.near),
                1.0,
            ],
        ])
    }

    pub fn set_projection(&mut self, projection: Projection) {
        self.projection = projection;
    }

    pub fn get_projection(&self) -> Projection {
        self.projection
    }
}

impl Camera for LookAtTargetCamera {
    fn get_model_view_matrix(&self) -> Mat4<f32> {
        let forward = (self.target - self.position).unit_vector();
        let right = Vec3::new(0.0, 1.0, 0.0).cross(&forward).unit_vector();
        let up = forward.cross(&right).unit_vector();

        Mat4::from([
            [right.x, up.x, -forward.x, 0.0],
            [right.y, up.y, -forward.y, 0.0],
            [right.z, up.z, -forward.z, 0.0],
            [
                -right.dot(self.position),
                -up.dot(self.position),
                forward.dot(self.position),
                1.0,
            ],
        ])
    }

    fn get_projection_matrix(&self) -> Mat4<f32> {
        match self.projection {
            Projection::Perspective => self.get_perspective_matrix(),
            Projection::Orthographic => self.get_orthographic_matrix(),
        }
    }
}
