use crate::camera::Camera;
use math::linalg::Vec3;
use wasm_bindgen::prelude::*;
use web_sys::{WebGl2RenderingContext, WebGlProgram, WebGlShader, js_sys};

pub trait DrawScene {
    fn draw(&self, renderer: &Renderer) -> Result<(), JsValue>;
}

pub struct TriangleBuffer {
    vertices: Vec<Vec3<f32>>,
    draw_wireframe: bool,
}

impl TriangleBuffer {
    pub fn from_slice(vertices: &[Vec3<f32>]) -> Self {
        Self {
            vertices: vertices.to_vec(),
            draw_wireframe: false,
        }
    }

    pub fn with_wireframe(mut self) -> Self {
        self.draw_wireframe = true;
        self
    }

    pub fn draw(&self, renderer: &Renderer) -> Result<(), JsValue> {
        let ctx = &renderer.context;
        let program = &renderer.program;

        let buffer = ctx.create_buffer().ok_or("Failed to create buffer")?;
        ctx.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&buffer));

        let mut buffer_size = self.vertices.len() * 3;

        if self.draw_wireframe {
            buffer_size *= 2;
        }

        let mut buffer = Vec::with_capacity(buffer_size);
        for (idx, vertex) in self.vertices.iter().enumerate() {
            buffer.push(vertex.x);
            buffer.push(vertex.y);
            buffer.push(vertex.z);

            if self.draw_wireframe {
                // Add barycentric coordinates (1, 0, 0) for the first vertex,
                // (0, 1, 0) for the second vertex, and (0, 0, 1) for the third vertex.
                match idx % 3 {
                    0 => {
                        buffer.push(1.0);
                        buffer.push(0.0);
                        buffer.push(0.0);
                    }
                    1 => {
                        buffer.push(0.0);
                        buffer.push(1.0);
                        buffer.push(0.0);
                    }
                    _ => {
                        buffer.push(0.0);
                        buffer.push(0.0);
                        buffer.push(1.0);
                    }
                }
            }
        }

        // Note that `Float32Array::view` is somewhat dangerous (hence the
        // `unsafe`!). This is creating a raw view into our module's
        // `WebAssembly.Memory` buffer, but if we allocate more pages for ourself
        // (aka do a memory allocation in Rust) it'll cause the buffer to change,
        // causing the `Float32Array` to be invalid.

        unsafe {
            let positions_array_buf_view = js_sys::Float32Array::view(&buffer);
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

        let stride = if self.draw_wireframe {
            6 * std::mem::size_of::<f32>() as i32
        } else {
            3 * std::mem::size_of::<f32>() as i32
        };

        let position_attribute_location = ctx.get_attrib_location(&program, "position");
        ctx.vertex_attrib_pointer_with_i32(
            position_attribute_location as u32,
            3,
            WebGl2RenderingContext::FLOAT,
            false,
            stride,
            0,
        );
        ctx.enable_vertex_attrib_array(position_attribute_location as u32);

        if self.draw_wireframe {
            let barycentric_attribute_location = ctx.get_attrib_location(&program, "barycentric");
            ctx.vertex_attrib_pointer_with_i32(
                barycentric_attribute_location as u32,
                3,
                WebGl2RenderingContext::FLOAT,
                false,
                stride,
                3 * std::mem::size_of::<f32>() as i32,
            );
            ctx.enable_vertex_attrib_array(barycentric_attribute_location as u32);
        }

        ctx.draw_arrays(
            WebGl2RenderingContext::TRIANGLES,
            0,
            self.vertices.len() as i32,
        );

        Ok(())
    }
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

        context.enable(WebGl2RenderingContext::DEPTH_TEST);
        context.enable(WebGl2RenderingContext::BLEND);
        context.blend_func(
            WebGl2RenderingContext::SRC_ALPHA,
            WebGl2RenderingContext::ONE_MINUS_SRC_ALPHA,
        );

        let ret = Self { context, program };

        Ok(ret)
    }

    pub fn get_context(&self) -> &WebGl2RenderingContext {
        &self.context
    }

    pub fn get_program(&self) -> &WebGlProgram {
        &self.program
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

    pub fn clear(&self, red: f32, green: f32, blue: f32) {
        self.context.clear_color(red, green, blue, 1.0);
        self.context.clear(
            WebGl2RenderingContext::COLOR_BUFFER_BIT | WebGl2RenderingContext::DEPTH_BUFFER_BIT,
        );
    }

    pub fn set_fragment_shader_color(
        &self,
        red: f32,
        green: f32,
        blue: f32,
    ) -> Result<(), JsValue> {
        let color: [f32; 3] = [red, green, blue]; // Red color for X-axis
        let color_location = self
            .context
            .get_uniform_location(&self.program, "color")
            .ok_or("Could not find color uniform")?;
        self.context
            .uniform3fv_with_f32_array(Some(&color_location), &color);

        Ok(())
    }

    pub fn draw_buffered_primitives(
        &self,
        vertices: &[f32],
        components_per_vertex: usize,
        mode: u32,
    ) -> Result<(), JsValue> {
        let ctx = &self.context;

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

        let position_attribute_location =
            self.context.get_attrib_location(&self.program, "position");
        ctx.vertex_attrib_pointer_with_i32(
            position_attribute_location as u32,
            3,
            WebGl2RenderingContext::FLOAT,
            false,
            0,
            0,
        );
        ctx.enable_vertex_attrib_array(position_attribute_location as u32);

        if mode == WebGl2RenderingContext::TRIANGLES {
            // How do i add 1,0,0,0,1,0,0,0,1 to each triangle into the
            // in vec3 barycentric; variable in glsl???
        }

        let vert_count = (vertices.len() / components_per_vertex) as i32;
        ctx.draw_arrays(mode, 0, vert_count);

        Ok(())
    }

    pub fn draw_scene<T: DrawScene>(&self, scene: &T) -> Result<(), JsValue> {
        scene.draw(self)?;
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
