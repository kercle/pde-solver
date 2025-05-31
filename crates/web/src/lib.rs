mod camera;
mod renderer;

use camera::LookAtTargetCamera;
use math::linalg::{Mat3, Vec3};
use wasm_bindgen::prelude::*;

use renderer::{DrawScene, Renderer};

#[wasm_bindgen]
pub struct TestScene {
    camera: LookAtTargetCamera,

    pub red: f32,
    pub green: f32,
    pub blue: f32,
}

impl DrawScene for TestScene {
    fn draw(&self, renderer: &Renderer) -> Result<(), JsValue> {
        renderer.clear();
        renderer.sync_camera(&self.camera)?;
        renderer.draw_triangle(self.red / 255.0, self.green / 255.0, self.blue / 255.0)?;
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
        Vec3::new(0.0, 0.0, -5.0),
        0.1,
        100.0,
        45.0,
        2.0,
        2.0,
    );

    let red = 255.0;
    let green = 0.0;
    let blue = 0.0;

    TestScene {
        camera,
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
