use num_traits::Float;

use crate::linalg::Vec2;

pub struct Triangle<T>(pub T, pub T, pub T);

pub struct MeshIterator<'a, T> {
    mesh: &'a TriangleMesh<T>,
    index: usize,
}

impl<T: Clone> Iterator for MeshIterator<'_, T> {
    type Item = Triangle<T>;

    fn next(&mut self) -> Option<Self::Item> {
        let ret = self.mesh.get_triangle(self.index);
        self.index += 1;
        ret
    }
}

pub struct TriangleMesh<T> {
    vertices: Vec<T>,
    triangles: Vec<(usize, usize, usize)>,
}

impl<T: Clone> TriangleMesh<T> {
    pub fn count(&self) -> usize {
        self.triangles.len()
    }

    pub fn get_vertex(&self, index: usize) -> Option<&T> {
        self.vertices.get(index)
    }

    pub fn get_triangle(&self, index: usize) -> Option<Triangle<T>> {
        let (ia, ib, ic) = self.triangles.get(index)?;

        Some(Triangle(
            self.vertices[*ia].clone(),
            self.vertices[*ib].clone(),
            self.vertices[*ic].clone(),
        ))
    }

    pub fn iter(&self) -> MeshIterator<T> {
        MeshIterator {
            mesh: self,
            index: 0,
        }
    }
}

impl<T: Float> TriangleMesh<Vec2<T>> {
    pub fn regular_lattice(
        xbound: (T, T),
        ybound: (T, T),
        num_vertices_width: usize,
        num_vertices_height: usize,
    ) -> Self {
        assert!(
            num_vertices_width > 1 && num_vertices_height > 1,
            "Mesh must have at least 2 vertices in each dimension"
        );

        let mut vertices = Vec::with_capacity(num_vertices_width * num_vertices_height);

        let width = (xbound.1 - xbound.0).abs();
        let height = (ybound.1 - ybound.0).abs();

        let x_start = xbound.0.min(xbound.1);
        let y_start = ybound.0.min(ybound.1);

        let spacing_x = width / T::from(num_vertices_width - 1).unwrap();
        let spacing_y = height / T::from(num_vertices_height - 1).unwrap();

        for y in 0..num_vertices_width {
            for x in 0..num_vertices_height {
                vertices.push(Vec2::new(
                    T::from(x).unwrap() * spacing_x + x_start,
                    T::from(y).unwrap() * spacing_y + y_start,
                ));
            }
        }

        let mut triangles =
            Vec::with_capacity((num_vertices_width - 1) * (num_vertices_height - 1) * 2);

        for iy in 0..(num_vertices_height - 1) {
            for ix in 0..(num_vertices_width - 1) {
                let i = iy * num_vertices_width + ix;
                triangles.push((i, i + num_vertices_width, i + 1));
                triangles.push((i + 1, i + num_vertices_width, i + num_vertices_width + 1));
            }
        }

        TriangleMesh {
            vertices,
            triangles,
        }
    }
}
