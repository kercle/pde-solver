pub mod reference_data;
mod shape;

mod d2 {
    use math::{
        apply_zipped,
        linalg::{Mat2, MatCoo, Vec2, VecN},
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

    struct PoissonProblem<T: Float> {
        mesh: TriangleMesh<Vec2<T>>,
        source_function: Box<dyn Fn(Vec2<T>) -> T>,
        boundary_function: Box<dyn Fn(Vec2<T>) -> T>,
    }

    impl<T: Float + From<f64>> PoissonProblem<T> {
        pub fn new(
            mesh: TriangleMesh<Vec2<T>>,
            source_function: Box<dyn Fn(Vec2<T>) -> T>,
            boundary_function: Box<dyn Fn(Vec2<T>) -> T>,
        ) -> Self {
            PoissonProblem {
                mesh,
                source_function,
                boundary_function,
            }
        }

        pub fn solve(&self) {
            let dimu = self.mesh.vertex_count(); // dimension of the discrete space
            let dimelu = 3; // number of dof per element

            let a = MatCoo::<T>::new(dimu, dimu);
            let b = VecN::<T>::zeros(dimu);
            let mut u_sol = VecN::<T>::zeros(dimu);

            let (xnod, ynod, weight) = quad5();
            let npts = weight.len();

            let sh = apply_zipped!(
                |x: f64, y: f64| { Shape1::<T>::eval(x.into(), y.into()) },
                xnod,
                ynod
            );

            let dx_sh = apply_zipped!(
                |x: f64, y: f64| { Shape1::<T>::eval_dx(x.into(), y.into()) },
                xnod,
                ynod
            );

            let dy_sh = apply_zipped!(
                |x: f64, y: f64| { Shape1::<T>::eval_dy(x.into(), y.into()) },
                xnod,
                ynod
            );
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use math::mesh::Triangle;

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
                (0.333333, 0.333333, 0.333333),
                (0.470142, 0.059716, 0.470142),
                (0.059716, 0.470142, 0.470142),
                (0.470142, 0.470142, 0.059716),
                (0.101287, 0.797427, 0.101287),
                (0.797427, 0.101287, 0.101287),
                (0.101287, 0.101287, 0.797427),
            ];

            apply_zipped!(
                |(u0, u1, u2): (f64, f64, f64), (v0, v1, v2): (f64, f64, f64)| {
                    assert!((u0 - v0).abs() < 1e-6);
                    assert!((u1 - v1).abs() < 1e-6);
                    assert!((u2 - v2).abs() < 1e-6);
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
                (-1.0, 1.0, 0.0),
                (-1.0, 1.0, 0.0),
                (-1.0, 1.0, 0.0),
                (-1.0, 1.0, 0.0),
                (-1.0, 1.0, 0.0),
                (-1.0, 1.0, 0.0),
                (-1.0, 1.0, 0.0),
            ];

            apply_zipped!(
                |(u0, u1, u2): (f64, f64, f64), (v0, v1, v2): (f64, f64, f64)| {
                    assert!((u0 - v0).abs() < 1e-6);
                    assert!((u1 - v1).abs() < 1e-6);
                    assert!((u2 - v2).abs() < 1e-6);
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
                (-1.0, 0.0, 1.0),
                (-1.0, 0.0, 1.0),
                (-1.0, 0.0, 1.0),
                (-1.0, 0.0, 1.0),
                (-1.0, 0.0, 1.0),
                (-1.0, 0.0, 1.0),
                (-1.0, 0.0, 1.0),
            ];

            apply_zipped!(
                |(u0, u1, u2): (f64, f64, f64), (v0, v1, v2): (f64, f64, f64)| {
                    assert!((u0 - v0).abs() < 1e-6);
                    assert!((u1 - v1).abs() < 1e-6);
                    assert!((u2 - v2).abs() < 1e-6);
                },
                dy_sh,
                expected_dy_sh
            );
        }
    }
}
