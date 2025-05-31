use crate::camera::Camera;
use wasm_bindgen::prelude::*;
use web_sys::{WebGl2RenderingContext, WebGlProgram, WebGlShader, js_sys};

pub trait DrawScene {
    fn draw(&self, renderer: &Renderer) -> Result<(), JsValue>;
}

#[wasm_bindgen]
pub struct Renderer {
    context: WebGl2RenderingContext,
    program: WebGlProgram,
}

impl Renderer {
    pub fn new(canvas: web_sys::HtmlCanvasElement) -> Result<Self, JsValue> {
        let context = canvas
            .get_context("webgl2")?
            .unwrap()
            .dyn_into::<WebGl2RenderingContext>()?;

        let vert_shader = compile_shader(
            &context,
            WebGl2RenderingContext::VERTEX_SHADER,
            include_str!("shaders/shader.vert"),
        )?;

        let frag_shader = compile_shader(
            &context,
            WebGl2RenderingContext::FRAGMENT_SHADER,
            include_str!("shaders/shader.frag"),
        )?;
        let program = link_program(&context, &vert_shader, &frag_shader)?;
        context.use_program(Some(&program));

        let ret = Self { context, program };

        Ok(ret)
    }

    pub fn sync_camera<T: Camera>(&self, camera: &T) -> Result<(), JsValue> {
        let model_view_matrix = self
            .context
            .get_uniform_location(&self.program, "modelViewMatrix")
            .ok_or("Could not find modelViewMatrix uniform")?;
        self.context.uniform_matrix4fv_with_f32_array(
            Some(&model_view_matrix),
            false,
            &camera.get_model_view_matrix().flatten(),
        );

        let projection_matrix = self
            .context
            .get_uniform_location(&self.program, "projectionMatrix")
            .ok_or("Could not find projectionMatrix uniform")?;
        self.context.uniform_matrix4fv_with_f32_array(
            Some(&projection_matrix),
            false,
            &camera.get_projection_matrix().flatten(),
        );

        Ok(())
    }

    pub fn clear(&self) {
        self.context.clear_color(0.0, 0.0, 0.0, 1.0);
        self.context.clear(WebGl2RenderingContext::COLOR_BUFFER_BIT);
    }

    pub fn draw_scene<T: DrawScene>(&self, scene: &T) -> Result<(), JsValue> {
        self.clear();
        scene.draw(self)?;
        Ok(())
    }

    pub fn draw_triangle(&self, red: f32, green: f32, blue: f32) -> Result<(), JsValue> {
        let vertices: [f32; 9] = [
            -0.7, -0.7, 1.0, // Vertex 1
            0.7, -0.7, 1.0, // Vertex 2
            0.0, 0.7, 1.0, // Vertex 3
        ];
        let color: [f32; 3] = [red, green, blue];

        let color_location = self
            .context
            .get_uniform_location(&self.program, "uColor")
            .ok_or("Could not find uColor uniform")?;
        self.context
            .uniform3fv_with_f32_array(Some(&color_location), &color);

        let position_attribute_location =
            self.context.get_attrib_location(&self.program, "position");

        let buffer = self
            .context
            .create_buffer()
            .ok_or("Failed to create buffer")?;
        self.context
            .bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&buffer));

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

            self.context.buffer_data_with_array_buffer_view(
                WebGl2RenderingContext::ARRAY_BUFFER,
                &positions_array_buf_view,
                WebGl2RenderingContext::STATIC_DRAW,
            );
        }

        let vao = self
            .context
            .create_vertex_array()
            .ok_or("Could not create vertex array object")?;
        self.context.bind_vertex_array(Some(&vao));

        self.context.vertex_attrib_pointer_with_i32(
            position_attribute_location as u32,
            3,
            WebGl2RenderingContext::FLOAT,
            false,
            0,
            0,
        );
        self.context
            .enable_vertex_attrib_array(position_attribute_location as u32);

        self.context.bind_vertex_array(Some(&vao));

        let vert_count = (vertices.len() / 3) as i32;
        self.context
            .draw_arrays(WebGl2RenderingContext::TRIANGLES, 0, vert_count);

        Ok(())
    }
}

fn compile_shader(
    context: &WebGl2RenderingContext,
    shader_type: u32,
    source: &str,
) -> Result<WebGlShader, String> {
    let shader = context
        .create_shader(shader_type)
        .ok_or_else(|| String::from("Unable to create shader object"))?;
    context.shader_source(&shader, source);
    context.compile_shader(&shader);

    if context
        .get_shader_parameter(&shader, WebGl2RenderingContext::COMPILE_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Ok(shader)
    } else {
        Err(context
            .get_shader_info_log(&shader)
            .unwrap_or_else(|| String::from("Unknown error creating shader")))
    }
}

fn link_program(
    context: &WebGl2RenderingContext,
    vert_shader: &WebGlShader,
    frag_shader: &WebGlShader,
) -> Result<WebGlProgram, String> {
    let program = context
        .create_program()
        .ok_or_else(|| String::from("Unable to create shader object"))?;

    context.attach_shader(&program, vert_shader);
    context.attach_shader(&program, frag_shader);
    context.link_program(&program);

    if context
        .get_program_parameter(&program, WebGl2RenderingContext::LINK_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Ok(program)
    } else {
        Err(context
            .get_program_info_log(&program)
            .unwrap_or_else(|| String::from("Unknown error creating program object")))
    }
}
