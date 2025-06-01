pub mod reference;

mod d2 {

    use math::{
        linalg::{Mat2, Vec2},
        mesh::{Triangle, TriangleMesh},
    };
    use num_traits::Float;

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

    impl PoissonProblem<f64> {
        pub fn new(
            mesh: TriangleMesh<Vec2<f64>>,
            source_function: Box<dyn Fn(Vec2<f64>) -> f64>,
            boundary_function: Box<dyn Fn(Vec2<f64>) -> f64>,
        ) -> Self {
            PoissonProblem {
                mesh,
                source_function,
                boundary_function,
            }
        }

        pub fn solve(&self) {
            // Implementation of the solver would go here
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
    }
}
