use math::linalg::Vec3;
use wasm_bindgen::JsValue;
use web_sys::{WebGl2RenderingContext, WebGlProgram, js_sys};

use crate::renderer::Renderer;

pub trait DrawableObject {
    fn draw(&self, renderer: &Renderer, program: &WebGlProgram) -> Result<(), JsValue>;
}

pub struct TriangleBuffer {
    vertices: Vec<Vec3<f64>>,
    draw_wireframe: bool,
}

impl TriangleBuffer {
    pub fn from_slice(vertices: &[Vec3<f64>]) -> Self {
        Self {
            vertices: vertices.to_vec(),
            draw_wireframe: false,
        }
    }

    pub fn with_wireframe(mut self) -> Self {
        self.draw_wireframe = true;
        self
    }
}

impl DrawableObject for TriangleBuffer {
    fn draw(&self, renderer: &Renderer, program: &WebGlProgram) -> Result<(), JsValue> {
        let ctx = renderer.get_context();

        let buffer = ctx.create_buffer().ok_or("Failed to create buffer")?;
        ctx.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&buffer));

        let mut buffer_size = self.vertices.len() * 3;

        if self.draw_wireframe {
            buffer_size *= 2;
        }

        let mut buffer = Vec::with_capacity(buffer_size);
        for (idx, vertex) in self.vertices.iter().enumerate() {
            buffer.extend_from_slice(&[vertex.x as f32, vertex.y as f32, vertex.z as f32]);

            if self.draw_wireframe {
                match idx % 3 {
                    0 => buffer.extend_from_slice(&[1.0, 0.0, 0.0]),
                    1 => buffer.extend_from_slice(&[0.0, 1.0, 0.0]),
                    _ => buffer.extend_from_slice(&[0.0, 0.0, 1.0]),
                };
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

        let position_attribute_location = ctx.get_attrib_location(program, "position");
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
            let barycentric_attribute_location = ctx.get_attrib_location(program, "barycentric");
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

pub struct LineBuffer {
    vertices: Vec<Vec3<f64>>,
    line_width: f32,
}

impl LineBuffer {
    pub fn from_slice(vertices: &[Vec3<f64>]) -> Self {
        Self {
            vertices: vertices.to_vec(),
            line_width: 1.0,
        }
    }

    pub fn with_line_width(mut self, line_width: f32) -> Self {
        self.line_width = line_width;
        self
    }
}

impl DrawableObject for LineBuffer {
    fn draw(&self, renderer: &Renderer, program: &WebGlProgram) -> Result<(), JsValue> {
        let ctx = renderer.get_context();

        ctx.line_width(self.line_width);

        let buffer = ctx.create_buffer().ok_or("Failed to create buffer")?;
        ctx.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&buffer));

        let mut buffer = Vec::with_capacity(self.vertices.len() * 3);
        for vertex in self.vertices.iter() {
            buffer.extend_from_slice(&[vertex.x as f32, vertex.y as f32, vertex.z as f32]);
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

        let position_attribute_location = ctx.get_attrib_location(program, "position");
        ctx.vertex_attrib_pointer_with_i32(
            position_attribute_location as u32,
            3,
            WebGl2RenderingContext::FLOAT,
            false,
            0,
            0,
        );
        ctx.enable_vertex_attrib_array(position_attribute_location as u32);

        ctx.draw_arrays(WebGl2RenderingContext::LINES, 0, self.vertices.len() as i32);

        Ok(())
    }
}
