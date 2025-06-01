mod camera;
mod renderer;

use camera::LookAtTargetCamera;
use math::{
    linalg::{Mat3, Vec2, Vec3},
    mesh::{Triangle, TriangleMesh},
};
use wasm_bindgen::prelude::*;

use renderer::{DrawScene, Renderer, TriangleBuffer};
use web_sys::WebGl2RenderingContext;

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
        func: &dyn Fn(f32, f32) -> f32,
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

        renderer.set_fragment_shader_color(self.red, self.green, self.blue)?;

        TriangleBuffer::from_slice(&vertices)
            .with_wireframe()
            .draw(renderer)
        // renderer.draw_buffered_primitives(
        //     &vertices,
        //     3,
        //     match mode {
        //         PlotMode::Faces => WebGl2RenderingContext::TRIANGLES,
        //         PlotMode::Wires => WebGl2RenderingContext::LINES,
        //     },
        // )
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
        self.plot_function(renderer, &|_x, _y| 0.0)?;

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
        &numpde::reference_data::femp1_poisson::meshes::P1,
        &numpde::reference_data::femp1_poisson::meshes::T1,
        &numpde::reference_data::femp1_poisson::meshes::E1,
    );

    TestScene {
        camera,
        mesh,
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
