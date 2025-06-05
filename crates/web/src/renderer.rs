use std::collections::HashMap;

use crate::{camera::Camera, draw::DrawableObject};
use wasm_bindgen::prelude::*;
use web_sys::{WebGl2RenderingContext, WebGlProgram, WebGlShader};

pub struct Shader<'a> {
    program: &'a WebGlProgram,
    context: &'a WebGl2RenderingContext,
}

impl Shader<'_> {
    pub fn set_color(&self, name: &str, red: f32, green: f32, blue: f32, alpha: f32) {
        let uniform_color_location = self.context.get_uniform_location(self.program, name);
        self.context
            .uniform4fv_with_f32_array(uniform_color_location.as_ref(), &[red, green, blue, alpha]);
    }

    pub fn set_float(&self, name: &str, value: f32) {
        let uniform_location = self.context.get_uniform_location(self.program, name);
        self.context
            .uniform1f(uniform_location.as_ref(), value);
    }
}

#[wasm_bindgen]
pub struct Renderer {
    context: WebGl2RenderingContext,
    shaders: HashMap<String, WebGlProgram>,
}

impl Renderer {
    pub fn new(canvas: web_sys::HtmlCanvasElement) -> Result<Self, JsValue> {
        let context = canvas
            .get_context("webgl2")?
            .unwrap()
            .dyn_into::<WebGl2RenderingContext>()?;

        context.enable(WebGl2RenderingContext::DEPTH_TEST);
        context.enable(WebGl2RenderingContext::BLEND);
        context.blend_func(
            WebGl2RenderingContext::SRC_ALPHA,
            WebGl2RenderingContext::ONE_MINUS_SRC_ALPHA,
        );

        let mut ret = Self {
            context,
            shaders: HashMap::new(),
        };

        ret.load_shader(
            "shader",
            include_str!("shaders/shader.vert"),
            include_str!("shaders/shader.frag"),
        )?;

        ret.load_shader(
            "plot3d",
            include_str!("shaders/plot3d.vert"),
            include_str!("shaders/plot3d.frag"),
        )?;

        Ok(ret)
    }

    pub fn load_shader(
        &mut self,
        name: &str,
        vert_src: &str,
        frag_src: &str,
    ) -> Result<(), JsValue> {
        let vert_shader = compile_shader(
            &self.context,
            WebGl2RenderingContext::VERTEX_SHADER,
            vert_src,
        )?;

        let frag_shader = compile_shader(
            &self.context,
            WebGl2RenderingContext::FRAGMENT_SHADER,
            frag_src,
        )?;

        let program = link_program(&self.context, &vert_shader, &frag_shader)?;
        self.shaders.insert(name.to_string(), program);

        Ok(())
    }

    pub fn use_shader(&self, name: &str) -> Result<Shader, JsValue> {
        if let Some(program) = self.shaders.get(name) {
            self.context.use_program(Some(program));
            Ok(Shader {
                program,
                context: &self.context,
            })
        } else {
            Err(JsValue::from_str(&format!("Program '{}' not found", name)))
        }
    }

    pub fn get_context(&self) -> &WebGl2RenderingContext {
        &self.context
    }

    pub fn sync_camera<T: Camera>(
        &self,
        camera: &T,
        program: &WebGlProgram,
    ) -> Result<(), JsValue> {
        let model_view_matrix = self
            .context
            .get_uniform_location(program, "modelViewMatrix")
            .ok_or("Could not find modelViewMatrix uniform")?;
        self.context.uniform_matrix4fv_with_f32_array(
            Some(&model_view_matrix),
            false,
            &camera.get_model_view_matrix().flatten(),
        );

        let projection_matrix = self
            .context
            .get_uniform_location(program, "projectionMatrix")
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

    pub fn clear_depth(&self) {
        self.context.clear(WebGl2RenderingContext::DEPTH_BUFFER_BIT);
    }

    pub fn set_uniform_4fv(
        &self,
        shader: &Shader,
        name: &str,
        value: &[f32; 4],
    ) -> Result<(), JsValue> {
        let location = self
            .context
            .get_uniform_location(shader.program, name)
            .ok_or_else(|| JsValue::from_str(&format!("Uniform '{}' not found", name)))?;
        self.context
            .uniform4fv_with_f32_array(Some(&location), value);
        Ok(())
    }

    pub fn draw_obj<T: DrawableObject, S: Camera>(
        &self,
        obj: &T,
        camera: &S,
        shader: Shader,
    ) -> Result<(), JsValue> {
        self.context.use_program(Some(shader.program));
        self.sync_camera(camera, shader.program)?;
        obj.draw(self, shader.program)?;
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
