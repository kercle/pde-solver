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

#[derive(Clone, Debug)]
pub struct TriangleMesh<T> {
    vertices: Vec<T>,
    triangles: Vec<(usize, usize, usize)>,
    boundary: Vec<usize>,
}

impl<T: Clone> TriangleMesh<T> {
    pub fn len(&self) -> usize {
        self.triangles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.triangles.is_empty()
    }

    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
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

    pub fn iter_triangle_indices(&self) -> impl Iterator<Item = (usize, usize, usize)> + '_ {
        self.triangles.iter().cloned()
    }

    pub fn iter_boundary_indices(&self) -> impl Iterator<Item = usize> + '_ {
        self.boundary.iter().cloned()
    }

    pub fn iter_interior_indices(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.vertex_count()).filter(|i| !self.boundary.contains(i))
    }
}

impl<T: Float> TriangleMesh<Vec2<T>> {
    pub fn from_matlab_data(
        vertices_raw: &[[T; 2]],
        triangles_raw: &[[usize; 4]],
        boundary_raw: &[(usize, usize, T, T, usize, usize, usize)],
    ) -> Self {
        let mut vertices = Vec::new();
        for vertex in vertices_raw {
            vertices.push(Vec2::new(vertex[0], vertex[1]));
        }

        let mut triangles = Vec::new();
        for triangle in triangles_raw {
            // Convert 1-based indices to 0-based
            let a = triangle[0] - 1;
            let b = triangle[1] - 1;
            let c = triangle[2] - 1;
            triangles.push((a, b, c));
        }

        let mut boundary = Vec::new();
        for (boundary_index, _, _, _, _, _, _) in boundary_raw.iter() {
            boundary.push(boundary_index - 1); // Convert 1-based to 0-based
        }

        Self {
            vertices,
            triangles,
            boundary,
        }
    }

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

        let mut boundary_bottom = Vec::with_capacity(num_vertices_width);
        let mut boundary_top = Vec::with_capacity(num_vertices_width);
        let mut boundary_left = Vec::with_capacity(num_vertices_height);
        let mut boundary_right = Vec::with_capacity(num_vertices_height);

        let width = (xbound.1 - xbound.0).abs();
        let height = (ybound.1 - ybound.0).abs();

        let x_start = xbound.0.min(xbound.1);
        let y_start = ybound.0.min(ybound.1);

        let spacing_x = width / T::from(num_vertices_width - 1).unwrap();
        let spacing_y = height / T::from(num_vertices_height - 1).unwrap();

        for y in 0..num_vertices_width {
            for x in 0..num_vertices_height {
                let current_vertex_index = vertices.len();

                vertices.push(Vec2::new(
                    T::from(x).unwrap() * spacing_x + x_start,
                    T::from(y).unwrap() * spacing_y + y_start,
                ));

                if y == 0 {
                    boundary_bottom.push(current_vertex_index); // Bottom edge
                } else if y == num_vertices_height - 1 {
                    boundary_top.insert(0, current_vertex_index); // Top edge
                } else if x == num_vertices_width - 1 {
                    boundary_left.push(current_vertex_index); // Left edge
                } else if x == 0 {
                    boundary_right.insert(0, current_vertex_index); // Right edge
                }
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

        let mut boundary = Vec::with_capacity(
            boundary_bottom.len() + boundary_top.len() + boundary_left.len() + boundary_right.len(),
        );

        boundary.extend_from_slice(&boundary_bottom);
        boundary.extend_from_slice(&boundary_right);
        boundary.extend_from_slice(&boundary_top);
        boundary.extend_from_slice(&boundary_left);

        TriangleMesh {
            vertices,
            triangles,
            boundary,
        }
    }
}
