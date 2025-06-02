mod camera;
mod renderer;

use std::f64::consts;

use camera::LookAtTargetCamera;
use math::{
    linalg::{Mat3, Vec2, Vec3},
    mesh::{Triangle, TriangleMesh},
};
use numpde::d2::PoissonProblem;
use wasm_bindgen::prelude::*;

use renderer::{DrawScene, Renderer, TriangleBuffer};
use web_sys::WebGl2RenderingContext;

#[wasm_bindgen]
pub struct TestScene {
    camera: LookAtTargetCamera,

    mesh: TriangleMesh<Vec2<f64>>,
    solution: Vec<f64>,

    pub red: f64,
    pub green: f64,
    pub blue: f64,
}

impl TestScene {
    pub fn plot_function(
        &self,
        renderer: &Renderer,
        func: &dyn Fn(f64, f64) -> f64,
    ) -> Result<(), JsValue> {
        let mut vertices = Vec::new();

        for triangle in self.mesh.iter() {
            let Triangle(v0, v1, v2) = triangle;

            let v0_z = func(v0.x, v0.y);
            let v1_z = func(v1.x, v1.y);
            let v2_z = func(v2.x, v2.y);

            vertices.extend_from_slice(&[
                Vec3::new(v0.x, v0_z, v0.y), // Vertex 1
                Vec3::new(v1.x, v1_z, v1.y), // Vertex 2
                Vec3::new(v2.x, v2_z, v2.y), // Vertex 3
            ]);
        }

        renderer.set_fragment_shader_color(self.red as f32, self.green as f32, self.blue as f32)?;

        TriangleBuffer::from_slice(&vertices)
            .with_wireframe()
            .draw(renderer)
    }

    pub fn plot_values(&self, renderer: &Renderer, values: &[f64]) -> Result<(), JsValue> {
        let mut vertices = Vec::new();

        for (idx_0, idx_1, idx_2) in self.mesh.iter_triangle_indices() {
            let (v0, v1, v2) = (
                self.mesh.get_vertex(idx_0).unwrap(),
                self.mesh.get_vertex(idx_1).unwrap(),
                self.mesh.get_vertex(idx_2).unwrap(),
            );

            vertices.extend_from_slice(&[
                Vec3::new(v0.x, values[idx_0], v0.y), // Vertex 1
                Vec3::new(v1.x, values[idx_1], v1.y), // Vertex 2
                Vec3::new(v2.x, values[idx_2], v2.y), // Vertex 3
            ]);
        }

        renderer.set_fragment_shader_color(self.red as f32, self.green as f32, self.blue as f32)?;

        TriangleBuffer::from_slice(&vertices)
            .with_wireframe()
            .draw(renderer)
    }

    pub fn draw_coordinate_system(
        &self,
        renderer: &Renderer,
        xbounds: (f32, f32),
        ybounds: (f32, f32),
        zbounds: (f32, f32),
    ) -> Result<(), JsValue> {
        let vertices = vec![
            xbounds.0, zbounds.0, ybounds.0, //
            xbounds.1, zbounds.0, ybounds.0, //
            xbounds.0, zbounds.0, ybounds.0, //
            xbounds.0, zbounds.1, ybounds.0, //
            xbounds.0, zbounds.0, ybounds.0, //
            xbounds.0, zbounds.0, ybounds.1, //
            xbounds.1, zbounds.1, ybounds.1, //
            xbounds.0, zbounds.1, ybounds.1, //
            xbounds.1, zbounds.1, ybounds.1, //
            xbounds.1, zbounds.0, ybounds.1, //
            xbounds.1, zbounds.1, ybounds.1, //
            xbounds.1, zbounds.1, ybounds.0, //
            xbounds.1, zbounds.1, ybounds.0, //
            xbounds.0, zbounds.1, ybounds.0, //
            xbounds.1, zbounds.1, ybounds.0, //
            xbounds.1, zbounds.0, ybounds.0, //
            xbounds.0, zbounds.0, ybounds.1, //
            xbounds.1, zbounds.0, ybounds.1, //
            xbounds.0, zbounds.0, ybounds.1, //
            xbounds.0, zbounds.1, ybounds.1, //
            xbounds.0, zbounds.1, ybounds.1, //
            xbounds.0, zbounds.1, ybounds.0, //
            xbounds.1, zbounds.0, ybounds.1, //
            xbounds.1, zbounds.0, ybounds.0, //
        ];

        renderer.set_fragment_shader_color(0.0, 0.0, 0.0)?;
        renderer.draw_buffered_primitives(&vertices, 3, WebGl2RenderingContext::LINES)
    }
}

impl DrawScene for TestScene {
    fn draw(&self, renderer: &Renderer) -> Result<(), JsValue> {
        renderer.clear(1.0, 1.0, 1.0);
        renderer.sync_camera(&self.camera)?;

        // self.plot_function(renderer, &|x, y| (x * y).sin() * (x + y).cos() + 0.4)?;
        // self.plot_function(renderer, &|_x, _y| 0.0)?;
        self.plot_values(renderer, &self.solution)?;

        self.draw_coordinate_system(renderer, (-1.0, 1.0), (-1.0, 1.0), (0.0, 1.0))?;

        Ok(())
    }
}

#[wasm_bindgen]
pub fn init() -> Result<Renderer, JsValue> {
    let document = web_sys::window().unwrap().document().unwrap();
    let canvas = document.get_element_by_id("canvas").unwrap();
    let canvas: web_sys::HtmlCanvasElement = canvas.dyn_into::<web_sys::HtmlCanvasElement>()?;

    let state = Renderer::new(canvas)?;

    Ok(state)
}

#[wasm_bindgen]
pub fn init_scene(width: f32, height: f32) -> TestScene {
    let camera = LookAtTargetCamera::new(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 2.2, -3.0),
        0.1,
        100.0,
        45.0,
        2.0 * width / height,
        2.0,
    );

    let red = 255.0;
    let green = 0.0;
    let blue = 0.0;

    // let mesh: TriangleMesh<Vec2<f32>> =
    //     TriangleMesh::regular_lattice((-1.0, 1.0), (-1.0, 1.0), 40, 40);
    let mesh = TriangleMesh::from_matlab_data(
        &numpde::reference_data::femp1_poisson::meshes::P5,
        &numpde::reference_data::femp1_poisson::meshes::T5,
        &numpde::reference_data::femp1_poisson::meshes::E5,
    );

    let f1 = |p: Vec2<f64>| {
        5.0 * consts::PI.powi(2) / 4.0
            * (consts::PI * p.x / 2.0).cos()
            * (consts::PI * p.y / 2.0).sin()
    };

    let _f2 = |p: Vec2<f64>| -2.0 * (p.x.powi(2) + p.y.powi(2) - 2.0);

    let poisson_problem = PoissonProblem::new(mesh.clone(), f1, |_| 0.0);

    let solution = poisson_problem.solve(1.0e-6, 1000).unwrap();

    TestScene {
        camera,
        mesh,
        solution: solution.as_slice().to_vec(),
        red,
        green,
        blue,
    }
}

#[wasm_bindgen]
pub fn resize_viewport(
    renderer: &Renderer,
    scene: &mut TestScene,
    width: f32,
    height: f32,
) -> Result<(), JsValue> {
    scene.camera.set_width(2.0 * width / height);
    scene.camera.set_height(2.0);
    renderer.draw_scene(scene)?;

    Ok(())
}

#[wasm_bindgen]
pub fn draw_scene(renderer: &Renderer, scene: &TestScene) -> Result<(), JsValue> {
    renderer.draw_scene(scene)?;
    Ok(())
}

#[wasm_bindgen]
pub fn zoom_canvas(
    renderer: &mut Renderer,
    scene: &mut TestScene,
    delta: f32,
) -> Result<(), JsValue> {
    let mut pos = scene.camera.get_position();

    let current_norm = pos.norm_l2();
    pos.normalize();

    if current_norm + delta < 0.01 {
        pos = pos * 0.01;
    } else {
        pos = pos * (current_norm + delta);
    }

    scene.camera.set_position(pos);
    renderer.draw_scene(scene)?;

    Ok(())
}

#[wasm_bindgen]
pub fn rotate_camera(
    renderer: &mut Renderer,
    scene: &mut TestScene,
    horizontal_angle: f32,
    vertical_angle: f32,
) -> Result<(), JsValue> {
    let target = scene.camera.get_target();
    let delta_pos = scene.camera.get_position() - target;

    let right = delta_pos.cross(&Vec3::unit_y()).unit_vector();

    let new_delta_pos = Mat3::rotation_y(horizontal_angle)
        * Mat3::from_axis_angle(&right, vertical_angle)
        * delta_pos;

    scene.camera.set_position(target + new_delta_pos);
    renderer.draw_scene(scene)?;

    Ok(())
}

#[wasm_bindgen]
pub fn reset_view(renderer: &mut Renderer, scene: &mut TestScene) -> Result<(), JsValue> {
    scene.camera.set_position(Vec3::new(0.0, 2.2, -3.0));
    renderer.draw_scene(scene)?;

    Ok(())
}
