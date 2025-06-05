mod camera;
mod draw;
mod renderer;

use std::collections::HashMap;

use calc::{parser, program::Program};
use camera::LookAtTargetCamera;
use draw::{LineBuffer, TriangleBuffer};
use math::{
    linalg::{Vec2, Vec3},
    mesh::{Triangle, TriangleMesh},
};
use numpde::d2::AdvectionDiffusionProblems;
use wasm_bindgen::prelude::*;

use renderer::Renderer;

use crate::camera::Projection;

type SourceFn2d = Box<dyn Fn(Vec2<f64>) -> f64>;

struct CustomFunction {
    program: Program,
    input_string: String,
    latex_representation: String,
}

impl CustomFunction {
    fn new(source: &str) -> Result<Self, String> {
        let ast = parser::parse(source)?;
        let program = ast.build_program(&HashMap::from([
            ("pi".to_string(), std::f64::consts::PI),
            ("e".to_string(), std::f64::consts::E),
        ]));

        Ok(Self {
            program,
            input_string: source.to_string(),
            latex_representation: ast.to_latex(),
        })
    }

    fn callable(&self, custom_variables: Vec<(String, f64)>) -> SourceFn2d {
        let program = self.program.clone();

        Box::new(move |p: Vec2<f64>| {
            let mut variables = custom_variables.clone();
            variables.extend_from_slice(&[("x".to_string(), p.x), ("y".to_string(), p.y)]);

            let variables_ref: Vec<(&str, f64)> =
                variables.iter().map(|(k, v)| (k.as_str(), *v)).collect();

            let result = program.clone().with_variables(&variables_ref).evaluate();

            if let Ok(result) = result {
                result
            } else {
                f64::NAN
            }
        })
    }
}

#[wasm_bindgen]
pub struct TestScene {
    camera: LookAtTargetCamera,

    mesh: TriangleMesh<Vec2<f64>>,
    source_function: CustomFunction,
    boundary_function: CustomFunction,
    solution: Vec<f64>,

    alpha: f64,
    beta: Vec2<f64>,

    custom_a: f64,
    custom_b: f64,
    custom_c: f64,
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

        renderer.draw_obj(
            &TriangleBuffer::from_slice(&vertices).with_wireframe(),
            &self.camera,
            renderer.use_shader("plot3d")?,
        )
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

        let z_low = values.iter().cloned().fold(f64::INFINITY, f64::min);
        let z_high = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);

        let shader = renderer.use_shader("plot3d")?;
        shader.set_float("zLow", z_low as f32);
        shader.set_float("zHigh", z_high as f32);
        renderer.draw_obj(
            &TriangleBuffer::from_slice(&vertices).with_wireframe(),
            &self.camera,
            shader,
        )
    }

    pub fn draw_coordinate_system(
        &self,
        renderer: &Renderer,
        xbounds: (f64, f64),
        ybounds: (f64, f64),
        zbounds: (f64, f64),
    ) -> Result<(), JsValue> {
        let vertices = vec![
            Vec3::new(xbounds.0, zbounds.0, ybounds.0), //
            Vec3::new(xbounds.1, zbounds.0, ybounds.0), //
            Vec3::new(xbounds.0, zbounds.0, ybounds.0), //
            Vec3::new(xbounds.0, zbounds.1, ybounds.0), //
            Vec3::new(xbounds.0, zbounds.0, ybounds.0), //
            Vec3::new(xbounds.0, zbounds.0, ybounds.1), //
            Vec3::new(xbounds.1, zbounds.1, ybounds.1), //
            Vec3::new(xbounds.0, zbounds.1, ybounds.1), //
            Vec3::new(xbounds.1, zbounds.1, ybounds.1), //
            Vec3::new(xbounds.1, zbounds.0, ybounds.1), //
            Vec3::new(xbounds.1, zbounds.1, ybounds.1), //
            Vec3::new(xbounds.1, zbounds.1, ybounds.0), //
            Vec3::new(xbounds.1, zbounds.1, ybounds.0), //
            Vec3::new(xbounds.0, zbounds.1, ybounds.0), //
            Vec3::new(xbounds.1, zbounds.1, ybounds.0), //
            Vec3::new(xbounds.1, zbounds.0, ybounds.0), //
            Vec3::new(xbounds.0, zbounds.0, ybounds.1), //
            Vec3::new(xbounds.1, zbounds.0, ybounds.1), //
            Vec3::new(xbounds.0, zbounds.0, ybounds.1), //
            Vec3::new(xbounds.0, zbounds.1, ybounds.1), //
            Vec3::new(xbounds.0, zbounds.1, ybounds.1), //
            Vec3::new(xbounds.0, zbounds.1, ybounds.0), //
            Vec3::new(xbounds.1, zbounds.0, ybounds.1), //
            Vec3::new(xbounds.1, zbounds.0, ybounds.0), //
        ];

        let shader = renderer.use_shader("shader")?;
        shader.set_color("color", 0.0, 0.0, 0.0, 1.0);
        renderer.draw_obj(&LineBuffer::from_slice(&vertices), &self.camera, shader)?;

        let omega_boundary_vertices = vec![
            Vec3::new(xbounds.0, 0.0, zbounds.0),
            Vec3::new(xbounds.1, 0.0, zbounds.0),
            Vec3::new(xbounds.1, 0.0, zbounds.0),
            Vec3::new(xbounds.1, 0.0, zbounds.1),
            Vec3::new(xbounds.1, 0.0, zbounds.1),
            Vec3::new(xbounds.0, 0.0, zbounds.1),
            Vec3::new(xbounds.0, 0.0, zbounds.1),
            Vec3::new(xbounds.0, 0.0, zbounds.0),
        ];

        let shader = renderer.use_shader("shader")?;
        shader.set_color("color", 0.0, 0.0, 0.0, 1.0);
        renderer.draw_obj(
            &LineBuffer::from_slice(&omega_boundary_vertices).with_line_width(2.0),
            &self.camera,
            shader,
        )
    }

    fn draw(&self, renderer: &Renderer) -> Result<(), JsValue> {
        renderer.clear(1.0, 1.0, 1.0);

        // self.plot_function(renderer, &|x, y| (x * y).sin() * (x + y).cos() + 0.4)?;
        // self.plot_function(renderer, &|_x, _y| 0.0)?;

        self.plot_values(renderer, &self.solution)?;
        self.draw_coordinate_system(renderer, (-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0))?;

        Ok(())
    }

    fn update_solution(&mut self) -> Result<(), JsValue> {
        let poisson_problem = AdvectionDiffusionProblems::new(
            self.mesh.clone(),
            self.alpha,
            self.beta,
            self.source_function.callable(self.get_custom_variables()),
            self.boundary_function.callable(self.get_custom_variables()),
        );
        let solution = poisson_problem.solve(1.0e-6, 1000)?;

        self.solution = solution.as_slice().to_vec();
        Ok(())
    }

    fn set_source_function(&mut self, source_function: String) -> Result<(), JsValue> {
        if self.source_function.input_string == source_function {
            return Ok(());
        }

        self.source_function =
            CustomFunction::new(&source_function).map_err(|e| JsValue::from_str(&e.to_string()))?;

        self.update_solution()?;
        Ok(())
    }

    fn set_boundary_function(&mut self, boundary_function: String) -> Result<(), JsValue> {
        if self.boundary_function.input_string == boundary_function {
            return Ok(());
        }

        self.boundary_function = CustomFunction::new(&boundary_function)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        self.update_solution()?;
        Ok(())
    }

    fn get_custom_variables(&self) -> Vec<(String, f64)> {
        vec![
            ("a".to_string(), self.custom_a),
            ("b".to_string(), self.custom_b),
            ("c".to_string(), self.custom_c),
        ]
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
        Vec3::new(1.8, 1.8, -3.0),
        0.1,
        100.0,
        45.0,
        2.0 * width / height,
        2.0,
    );

    // let mesh: TriangleMesh<Vec2<f64>> =
    //     TriangleMesh::regular_lattice((-1.0, 1.0), (-1.0, 1.0), 31, 31);
    let mesh = TriangleMesh::from_matlab_data(
        &numpde::reference_data::femp1_poisson::meshes::P4,
        &numpde::reference_data::femp1_poisson::meshes::T4,
        &numpde::reference_data::femp1_poisson::meshes::E4,
    );

    let source_function = CustomFunction::new("5*pi^2/4*cos(pi*x/2)*sin(pi*y/2)").unwrap();
    let boundary_function = CustomFunction::new("0").unwrap();
    let poisson_problem = AdvectionDiffusionProblems::new(
        mesh.clone(),
        1.0,
        Vec2::new(0.0, 0.0),
        source_function.callable(Vec::new()),
        |_| 0.0,
    );

    let solution = poisson_problem.solve(1.0e-6, 1000).unwrap();

    TestScene {
        camera,
        mesh,
        source_function,
        boundary_function,
        solution: solution.as_slice().to_vec(),
        alpha: 1.0,
        beta: Vec2::new(0.0, 0.0),
        custom_a: 0.0,
        custom_b: 0.0,
        custom_c: 0.0,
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

    renderer
        .get_context()
        .viewport(0, 0, width as i32, height as i32);
    scene.draw(renderer)?;

    Ok(())
}

#[wasm_bindgen]
pub fn draw_scene(renderer: &Renderer, scene: &TestScene) -> Result<(), JsValue> {
    scene.draw(renderer)?;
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
    scene.draw(renderer)?;

    Ok(())
}

#[wasm_bindgen]
pub fn rotate_camera(
    renderer: &mut Renderer,
    scene: &mut TestScene,
    horizontal_angle: f32,
    vertical_angle: f32,
) -> Result<(), JsValue> {
    scene.camera.rotate(horizontal_angle, vertical_angle);
    scene.draw(renderer)?;

    Ok(())
}

#[wasm_bindgen]
pub fn reset_view(renderer: &mut Renderer, scene: &mut TestScene) -> Result<(), JsValue> {
    scene.camera.set_position(Vec3::new(1.8, 1.8, -3.0));
    scene.draw(renderer)
}

#[wasm_bindgen]
pub fn toggle_projection(renderer: &mut Renderer, scene: &mut TestScene) -> Result<(), JsValue> {
    if scene.camera.get_projection() == Projection::Orthographic {
        scene.camera.set_projection(Projection::Perspective);
    } else {
        scene.camera.set_projection(Projection::Orthographic);
    }
    scene.draw(renderer)?;

    Ok(())
}

#[wasm_bindgen]
pub fn render_with_mesh(
    renderer: &Renderer,
    scene: &mut TestScene,
    mesh: &str,
) -> Result<(), JsValue> {
    let mesh = match mesh {
        "P1" => TriangleMesh::from_matlab_data(
            &numpde::reference_data::femp1_poisson::meshes::P1,
            &numpde::reference_data::femp1_poisson::meshes::T1,
            &numpde::reference_data::femp1_poisson::meshes::E1,
        ),
        "P2" => TriangleMesh::from_matlab_data(
            &numpde::reference_data::femp1_poisson::meshes::P2,
            &numpde::reference_data::femp1_poisson::meshes::T2,
            &numpde::reference_data::femp1_poisson::meshes::E2,
        ),
        "P3" => TriangleMesh::from_matlab_data(
            &numpde::reference_data::femp1_poisson::meshes::P3,
            &numpde::reference_data::femp1_poisson::meshes::T3,
            &numpde::reference_data::femp1_poisson::meshes::E3,
        ),
        "P4" => TriangleMesh::from_matlab_data(
            &numpde::reference_data::femp1_poisson::meshes::P4,
            &numpde::reference_data::femp1_poisson::meshes::T4,
            &numpde::reference_data::femp1_poisson::meshes::E4,
        ),
        "P5" => TriangleMesh::from_matlab_data(
            &numpde::reference_data::femp1_poisson::meshes::P5,
            &numpde::reference_data::femp1_poisson::meshes::T5,
            &numpde::reference_data::femp1_poisson::meshes::E5,
        ),
        _ => return Err(JsValue::from_str("Unknown mesh type")),
    };

    scene.mesh = mesh;
    scene.update_solution()?;

    scene.draw(renderer)
}

#[wasm_bindgen]
pub fn render_with_source_function(
    renderer: &Renderer,
    scene: &mut TestScene,
    source_function: String,
) -> Result<String, JsValue> {
    scene.set_source_function(source_function)?;
    scene.draw(renderer)?;
    Ok(scene.source_function.latex_representation.clone())
}

#[wasm_bindgen]
pub fn render_with_boundary_function(
    renderer: &Renderer,
    scene: &mut TestScene,
    boundary_function: String,
) -> Result<String, JsValue> {
    scene.set_boundary_function(boundary_function)?;
    scene.draw(renderer)?;
    Ok(scene.boundary_function.latex_representation.clone())
}

#[wasm_bindgen]
pub fn update_alpha_beta(
    renderer: &Renderer,
    scene: &mut TestScene,
    alpha: f64,
    beta_x: f64,
    beta_y: f64,
) -> Result<(), JsValue> {
    scene.alpha = alpha;
    scene.beta = Vec2::new(beta_x, beta_y);

    scene.update_solution()?;
    scene.draw(renderer)?;
    Ok(())
}

#[wasm_bindgen]
pub fn update_custom_variable(
    renderer: &Renderer,
    scene: &mut TestScene,
    variable: String,
    value: f64,
) -> Result<(), JsValue> {
    match variable.as_str() {
        "a" => scene.custom_a = value,
        "b" => scene.custom_b = value,
        "c" => scene.custom_c = value,
        _ => return Err(JsValue::from_str("Unknown variable")),
    }

    scene.update_solution()?;
    scene.draw(renderer)?;
    Ok(())
}
