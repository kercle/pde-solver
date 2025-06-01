mod camera;
mod renderer;

use camera::LookAtTargetCamera;
use math::{
    linalg::{Mat3, Vec2, Vec3},
    mesh::{Triangle, TriangleMesh},
};
use wasm_bindgen::prelude::*;

use renderer::{DrawScene, Renderer};
use web_sys::WebGl2RenderingContext;

pub enum PlotMode {
    Faces,
    Wires,
}

#[wasm_bindgen]
pub struct TestScene {
    camera: LookAtTargetCamera,

    mesh: TriangleMesh<Vec2<f32>>,

    pub red: f32,
    pub green: f32,
    pub blue: f32,
}

impl TestScene {
    pub fn plot_function(
        &self,
        renderer: &Renderer,
        mode: PlotMode,
        func: &dyn Fn(f32, f32) -> f32,
    ) -> Result<(), JsValue> {
        let mut vertices = Vec::new();

        for triangle in self.mesh.iter() {
            let Triangle(v0, v1, v2) = triangle;

            let v0_z = func(v0.x, v0.y);
            let v1_z = func(v1.x, v1.y);
            let v2_z = func(v2.x, v2.y);

            match mode {
                PlotMode::Faces => vertices.extend_from_slice(&[
                    v0.x, v0_z, v0.y, // Vertex 1
                    v1.x, v1_z, v1.y, // Vertex 2
                    v2.x, v2_z, v2.y, // Vertex 3
                ]),
                PlotMode::Wires => vertices.extend_from_slice(&[
                    v0.x, v0_z, v0.y, // Vertex 1
                    v1.x, v1_z, v1.y, // Vertex 2
                    v1.x, v1_z, v1.y, // Vertex 2
                    v2.x, v2_z, v2.y, // Vertex 3
                    v2.x, v2_z, v2.y, // Vertex 3
                    v0.x, v0_z, v0.y, // Vertex 1
                ]),
            };
        }

        renderer.set_fragment_shader_color(self.red, self.green, self.blue)?;
        renderer.draw_buffered_primitives(
            &vertices,
            3,
            match mode {
                PlotMode::Faces => WebGl2RenderingContext::TRIANGLES,
                PlotMode::Wires => WebGl2RenderingContext::LINES,
            },
        )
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

        self.draw_coordinate_system(renderer, (-1.0, 1.0), (-1.0, 1.0), (0.0, 1.0))?;

        self.plot_function(renderer, PlotMode::Wires, &|_, _| 0.0)?;
        self.plot_function(renderer, PlotMode::Faces, &|x, y| {
            (x * y).sin() * (x + y).cos() + 0.4
        })?;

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
pub fn init_scene() -> TestScene {
    let camera = LookAtTargetCamera::new(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 2.2, -3.0),
        0.1,
        100.0,
        45.0,
        2.0,
        2.0,
    );

    let red = 255.0;
    let green = 0.0;
    let blue = 0.0;

    let mesh = TriangleMesh::regular_lattice((-1.0, 1.0), (-1.0, 1.0), 10, 10);

    TestScene {
        camera,
        mesh,
        red,
        green,
        blue,
    }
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

    let current_norm = pos.norm();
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
    let mut pos = scene.camera.get_position();
    pos = Mat3::rotation_y(horizontal_angle) * Mat3::rotation_x(vertical_angle) * pos;
    scene.camera.set_position(pos);

    scene.camera.set_position(pos);
    renderer.draw_scene(scene)?;

    Ok(())
}
