pub mod reference_data;
mod shape;

pub mod d2 {
    use math::{
        apply_zipped,
        linalg::{
            Mat2, MatCoo, Vec2, VecN,
            solvers::{preconditioners, sparse::solve_cgs},
        },
        mesh::{Triangle, TriangleMesh},
        nintegrate::quad5,
    };
    use num_traits::Float;

    use super::shape::d2::{Shape1, ShapeFunction};

    fn reference_element_affine<T: Float>(triag: Triangle<Vec2<T>>) -> (Mat2<T>, Vec2<T>) {
        let Triangle(p0, p1, p2) = triag;

        let transform_matrix = Mat2::from_slices([
            [p1.x - p0.x, p2.x - p0.x], //
            [p1.y - p0.y, p2.y - p0.y], //
        ]);

        let shift_vector = Vec2::new(p0.x, p0.y);

        (transform_matrix, shift_vector)
    }

    pub struct AdvectionDiffusionProblems<'a, T: Float> {
        // α∇²u + β·∇u = f
        // u = g on ∂Ω
        mesh: TriangleMesh<Vec2<T>>,
        source_function: Box<dyn Fn(Vec2<T>) -> T + 'a>,
        boundary_function: Box<dyn Fn(Vec2<T>) -> T + 'a>,

        // parameters:
        alpha: T,
        beta: Vec2<T>,

        // precomputed data:
        quadrature_data: Vec<(T, T, T)>, // xnod, ynod, weight
        shape_data: Vec<<Shape1<T> as ShapeFunction<T>>::OutputType>, // shape function values
        dx_shape_data: Vec<<Shape1<T> as ShapeFunction<T>>::OutputType>, // shape function derivatives in x
        dy_shape_data: Vec<<Shape1<T> as ShapeFunction<T>>::OutputType>, // shape function derivatives in y
    }

    impl<'a, T: Float + 'static> AdvectionDiffusionProblems<'a, T> {
        pub fn new(
            mesh: TriangleMesh<Vec2<T>>,
            alpha: T,
            beta: Vec2<T>,
            source_function: impl Fn(Vec2<T>) -> T + 'a,
            boundary_function: impl Fn(Vec2<T>) -> T + 'a,
        ) -> Self {
            let (xnod, ynod, weight) = quad5();

            let sh = apply_zipped!(
                |x: f64, y: f64| { Shape1::<T>::eval(T::from(x).unwrap(), T::from(y).unwrap()) },
                xnod,
                ynod
            );

            let dx_sh = apply_zipped!(
                |x: f64, y: f64| { Shape1::<T>::eval_dx(T::from(x).unwrap(), T::from(y).unwrap()) },
                xnod,
                ynod
            );

            let dy_sh = apply_zipped!(
                |x: f64, y: f64| { Shape1::<T>::eval_dy(T::from(x).unwrap(), T::from(y).unwrap()) },
                xnod,
                ynod
            );

            let quadrature_data = xnod
                .iter()
                .zip(ynod.iter())
                .zip(weight.iter())
                .map(|((&x, &y), &w)| {
                    (
                        T::from(x).unwrap(),
                        T::from(y).unwrap(),
                        T::from(w).unwrap(),
                    )
                })
                .collect();

            AdvectionDiffusionProblems {
                mesh,
                source_function: Box::new(source_function),
                boundary_function: Box::new(boundary_function),

                alpha,
                beta,

                quadrature_data,
                shape_data: sh,
                dx_shape_data: dx_sh,
                dy_shape_data: dy_sh,
            }
        }

        pub fn solve(&self, tolerance: T, num_iterations: usize) -> Result<VecN<T>, String> {
            let dimu = self.mesh.vertex_count(); // dimension of the discrete space

            let mut a = MatCoo::<T>::new(dimu, dimu);
            let mut b = VecN::<T>::zeros(dimu);

            let triangle_iter = self.mesh.iter_triangle_indices().zip(self.mesh.iter());

            for (vert_indices, triangle) in triangle_iter {
                let (mat_t, vec_s) = reference_element_affine(triangle);

                let mat_t_trans_inv = mat_t
                    .transpose()
                    .inverse()
                    .ok_or("Failed to compute inverse of transformation matrix")?;

                let jacobian = mat_t.det();

                for k in 0..self.quadrature_data.len() {
                    let (x, y, w) = &self.quadrature_data[k];

                    let pp = mat_t * Vec2::new(*x, *y) + vec_s;
                    let dv = *w * jacobian * T::from(0.5).unwrap();

                    let src = (self.source_function)(pp);

                    let vert_indices = [vert_indices.0, vert_indices.1, vert_indices.2];

                    for (j, jj) in vert_indices.into_iter().enumerate() {
                        let dxsh = self.dx_shape_data[k][j];
                        let dysh = self.dy_shape_data[k][j];
                        let gradshj: Vec2<T> = mat_t_trans_inv * Vec2::new(dxsh, dysh);

                        for (i, ii) in vert_indices.into_iter().enumerate() {
                            let dxshi = self.dx_shape_data[k][i];
                            let dyshi = self.dy_shape_data[k][i];
                            let gradshi = mat_t_trans_inv * Vec2::new(dxshi, dyshi);

                            let diffusion_contrib = self.alpha * gradshi.dot(&gradshj);
                            let advection_contrib = self.beta.dot(&gradshi) * self.shape_data[k][j];

                            let contrib = (diffusion_contrib + advection_contrib) * dv;
                            a[(jj, ii)] = a[(jj, ii)] + contrib;
                        }

                        b[jj] = b[jj] + src * self.shape_data[k][j] * dv;
                    }
                }
            }

            let mut b_correction = VecN::<T>::zeros(dimu);
            for idx in self.mesh.iter_boundary_indices() {
                let p = self
                    .mesh
                    .get_vertex(idx)
                    .ok_or("Boundary vertex index out of bounds")?;

                b_correction[idx] = (self.boundary_function)(*p);
            }

            b = &b - (&a * &b_correction);

            let interior_indices: Vec<usize> = self.mesh.iter_interior_indices().collect();

            let sub_a = a.sub_matrix(&interior_indices, &interior_indices);
            let sub_b = b.sub_vector(&interior_indices);

            assert!(
                sub_a.rows() == interior_indices.len(),
                "Submatrix A has incorrect number of rows"
            );

            let red_u_sol = solve_cgs(
                sub_a,
                sub_b,
                tolerance,
                num_iterations,
                Some(&preconditioners::jacobi),
            );

            let mut u_sol = b_correction;
            for (i, &idx) in interior_indices.iter().enumerate() {
                u_sol[idx] = red_u_sol[i];
            }

            Ok(u_sol)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use math::mesh::Triangle;
        use num_traits::Pow;

        #[test]
        fn test_reference_element_affine() {
            let triag = Triangle(
                Vec2::new(-0.3333, 1.0),
                Vec2::new(-1.0, 1.0),
                Vec2::new(-0.4287, 0.4011),
            );
            let (transform_matrix, shift_vector) = reference_element_affine(triag);

            let expected_matrix = Mat2::from_slices([
                [-0.6667, -0.0954], //
                [0.0, -0.5989],     //
            ]);
            let expected_vector = Vec2::new(-0.3333, 1.0);

            assert!((transform_matrix - expected_matrix).norm_l1() < f64::EPSILON);
            assert!((shift_vector - expected_vector).norm_l1() < f64::EPSILON);
        }

        #[test]
        fn test_quad5_with_shape_function() {
            let (xnod, ynod, _) = quad5();

            let sh = apply_zipped!(|x: f64, y: f64| { Shape1::<f64>::eval(x, y) }, xnod, ynod);

            let expected_sh = [
                [0.333333, 0.333333, 0.333333],
                [0.470142, 0.059716, 0.470142],
                [0.059716, 0.470142, 0.470142],
                [0.470142, 0.470142, 0.059716],
                [0.101287, 0.797427, 0.101287],
                [0.797427, 0.101287, 0.101287],
                [0.101287, 0.101287, 0.797427],
            ];

            let _ = apply_zipped!(
                |u: [f64; 3], v: [f64; 3]| {
                    assert!((u[0] - v[0]).abs() < 1e-6);
                    assert!((u[1] - v[1]).abs() < 1e-6);
                    assert!((u[2] - v[2]).abs() < 1e-6);
                },
                sh,
                expected_sh
            );

            let dx_sh = apply_zipped!(
                |x: f64, y: f64| { Shape1::<f64>::eval_dx(x, y) },
                xnod,
                ynod
            );

            let expected_dx_sh = [
                [-1.0, 1.0, 0.0],
                [-1.0, 1.0, 0.0],
                [-1.0, 1.0, 0.0],
                [-1.0, 1.0, 0.0],
                [-1.0, 1.0, 0.0],
                [-1.0, 1.0, 0.0],
                [-1.0, 1.0, 0.0],
            ];

            let _ = apply_zipped!(
                |u: [f64; 3], v: [f64; 3]| {
                    assert!((u[0] - v[0]).abs() < 1e-6);
                    assert!((u[1] - v[1]).abs() < 1e-6);
                    assert!((u[2] - v[2]).abs() < 1e-6);
                },
                dx_sh,
                expected_dx_sh
            );

            let dy_sh = apply_zipped!(
                |x: f64, y: f64| { Shape1::<f64>::eval_dy(x, y) },
                xnod,
                ynod
            );

            let expected_dy_sh = [
                [-1.0, 0.0, 1.0],
                [-1.0, 0.0, 1.0],
                [-1.0, 0.0, 1.0],
                [-1.0, 0.0, 1.0],
                [-1.0, 0.0, 1.0],
                [-1.0, 0.0, 1.0],
                [-1.0, 0.0, 1.0],
            ];

            let _ = apply_zipped!(
                |u: [f64; 3], v: [f64; 3]| {
                    assert!((u[0] - v[0]).abs() < 1e-6);
                    assert!((u[1] - v[1]).abs() < 1e-6);
                    assert!((u[2] - v[2]).abs() < 1e-6);
                },
                dy_sh,
                expected_dy_sh
            );
        }

        #[test]
        fn test_poisson_problem_mesh_1() {
            let mesh = TriangleMesh::from_matlab_data(
                &crate::reference_data::femp1_poisson::meshes::P1,
                &crate::reference_data::femp1_poisson::meshes::T1,
                &crate::reference_data::femp1_poisson::meshes::E1,
            );

            let poisson_problem = AdvectionDiffusionProblems::new(
                mesh,
                1.0,
                Vec2::new(0.0, 0.0),
                |p| -2.0 * (p.x.pow(2) + p.y.pow(2) - 2.0), // -2(x²+y²-2)
                |_| 0.0,                                    // Dirichlet boundary condition
            );

            let result = poisson_problem
                .solve(1.0e-6, 1000)
                .expect("Failed to solve Poisson problem");

            let expected_solution = VecN::from_slice(&[
                0.0,    //
                0.0,    //
                0.0,    //
                0.0,    //
                0.0,    //
                0.0,    //
                0.0,    //
                0.0,    //
                0.0,    //
                0.0,    //
                0.0,    //
                0.0,    //
                0.8995, //
                0.6410, //
                0.6673, //
                0.7237, //
                0.7970, //
            ]);

            assert!(
                (&result - &expected_solution).norm_l1() < 1.0e-3,
                "Solution does not match expected result"
            );
        }
    }
}
