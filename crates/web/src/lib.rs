mod camera;
mod renderer;

use camera::LookAtTargetCamera;
use math::linalg::{Mat3, Vec3};
use wasm_bindgen::prelude::*;

use renderer::{DrawScene, Renderer};
use web_sys::{WebGl2RenderingContext, js_sys};

#[wasm_bindgen]
pub struct TestScene {
    camera: LookAtTargetCamera,

    pub red: f32,
    pub green: f32,
    pub blue: f32,
}

impl TestScene {
    pub fn draw_triangle(
        &self,
        renderer: &Renderer,
        red: f32,
        green: f32,
        blue: f32,
    ) -> Result<(), JsValue> {
        let ctx = renderer.get_context();
        let program = renderer.get_program();

        let vertices: [f32; 9] = [
            -0.7, -0.7, 1.0, // Vertex 1
            0.7, -0.7, 1.0, // Vertex 2
            0.0, 0.7, 1.0, // Vertex 3
        ];
        let color: [f32; 3] = [red, green, blue];

        let color_location = ctx
            .get_uniform_location(program, "uColor")
            .ok_or("Could not find uColor uniform")?;
        ctx.uniform3fv_with_f32_array(Some(&color_location), &color);

        let position_attribute_location = ctx.get_attrib_location(program, "position");

        let buffer = ctx.create_buffer().ok_or("Failed to create buffer")?;
        ctx.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&buffer));

        // Note that `Float32Array::view` is somewhat dangerous (hence the
        // `unsafe`!). This is creating a raw view into our module's
        // `WebAssembly.Memory` buffer, but if we allocate more pages for ourself
        // (aka do a memory allocation in Rust) it'll cause the buffer to change,
        // causing the `Float32Array` to be invalid.
        //
        // As a result, after `Float32Array::view` we have to be very careful not to
        // do any memory allocations before it's dropped.
        unsafe {
            let positions_array_buf_view = js_sys::Float32Array::view(&vertices);

            ctx.buffer_data_with_array_buffer_view(
                WebGl2RenderingContext::ARRAY_BUFFER,
                &positions_array_buf_view,
                WebGl2RenderingContext::STATIC_DRAW,
            );
        }

        let vao = ctx
            .create_vertex_array()
            .ok_or("Could not create vertex array object")?;
        ctx.bind_vertex_array(Some(&vao));

        ctx.vertex_attrib_pointer_with_i32(
            position_attribute_location as u32,
            3,
            WebGl2RenderingContext::FLOAT,
            false,
            0,
            0,
        );
        ctx.enable_vertex_attrib_array(position_attribute_location as u32);

        ctx.bind_vertex_array(Some(&vao));

        let vert_count = (vertices.len() / 3) as i32;
        ctx.draw_arrays(WebGl2RenderingContext::TRIANGLES, 0, vert_count);

        Ok(())
    }

    pub fn draw_coordinate_system(
        &self,
        renderer: &Renderer,
        xbounds: (f32, f32),
        ybounds: (f32, f32),
        zbounds: (f32, f32),
    ) -> Result<(), JsValue> {
        let ctx = renderer.get_context();
        let program = renderer.get_program();
        let vertices: [f32; 18] = [
            xbounds.0, 0.0, 0.0, // X-axis start
            xbounds.1, 0.0, 0.0, // X-axis end
            0.0, ybounds.0, 0.0, // Y-axis start
            0.0, ybounds.1, 0.0, // Y-axis end
            0.0, 0.0, zbounds.0, // Z-axis start
            0.0, 0.0, zbounds.1, // Z-axis end
        ];
        let color: [f32; 3] = [0.0, 0.0, 0.0]; // Red color for X-axis
        let color_location = ctx
            .get_uniform_location(program, "uColor")
            .ok_or("Could not find uColor uniform")?;
        ctx.uniform3fv_with_f32_array(Some(&color_location), &color);
        let position_attribute_location = ctx.get_attrib_location(program, "position");
        let buffer = ctx.create_buffer().ok_or("Failed to create buffer")?;
        ctx.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&buffer));
        // Note that `Float32Array::view` is somewhat dangerous (hence the
        // `unsafe`!). This is creating a raw view into our module's
        // `WebAssembly.Memory` buffer, but if we allocate more pages for ourself
        // (aka do a memory allocation in Rust) it'll cause the buffer to change,
        // causing the `Float32Array` to be invalid.
        unsafe {
            let positions_array_buf_view = js_sys::Float32Array::view(&vertices);
            ctx.buffer_data_with_array_buffer_view(
                WebGl2RenderingContext::ARRAY_BUFFER,
                &positions_array_buf_view,
                WebGl2RenderingContext::STATIC_DRAW,
            );
        }
        let vao = ctx
            .create_vertex_array()
            .ok_or("Could not create vertex array object")?;
        ctx.bind_vertex_array(Some(&vao));
        ctx.vertex_attrib_pointer_with_i32(
            position_attribute_location as u32,
            3,
            WebGl2RenderingContext::FLOAT,
            false,
            0,
            0,
        );
        ctx.enable_vertex_attrib_array(position_attribute_location as u32);
        ctx.bind_vertex_array(Some(&vao));
        let vert_count = (vertices.len() / 3) as i32;
        ctx.draw_arrays(WebGl2RenderingContext::LINES, 0, vert_count);
        Ok(())
    }
}

impl DrawScene for TestScene {
    fn draw(&self, renderer: &Renderer) -> Result<(), JsValue> {
        renderer.clear(1.0, 1.0, 1.0);
        renderer.sync_camera(&self.camera)?;

        self.draw_coordinate_system(
            renderer,
            (-1.0, 1.0),
            (-1.0, 1.0),
            (-1.0, 1.0),
        )?;

        self.draw_triangle(
            renderer,
            self.red / 255.0,
            self.green / 255.0,
            self.blue / 255.0,
        )?;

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
