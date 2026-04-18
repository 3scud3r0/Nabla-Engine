use glam::{Vec3, Vec4};

use crate::math::safe_normalize;

#[derive(Clone, Debug)]
pub struct Mesh {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub tangents: Vec<Vec4>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuMeshlet {
    pub vertex_offset: u32,
    pub vertex_count: u32,
    pub triangle_offset: u32,
    pub triangle_count: u32,
    pub bounds_center: [f32; 3],
    pub bounds_radius: f32,
    pub cone_axis: [f32; 3],
    pub cone_cutoff: f32,
    pub lod_error: f32,
    pub material_id: u32,
    pub _pad: [u32; 2],
}

#[derive(Clone, Debug)]
pub struct Meshlet {
    pub vertex_indices: Vec<u32>,
    pub local_triangles: Vec<[u32; 3]>,
    pub bounds_center: Vec3,
    pub bounds_radius: f32,
    pub cone_axis: Vec3,
    pub cone_cutoff: f32,
    pub lod_error: f32,
    pub material_id: u32,
}

impl Mesh {
    pub fn cube(size: f32) -> Self {
        let s = size * 0.5;
        let positions = vec![
            Vec3::new(-s,-s,-s), Vec3::new(s,-s,-s), Vec3::new(s,s,-s), Vec3::new(-s,s,-s),
            Vec3::new(-s,-s,s),  Vec3::new(s,-s,s),  Vec3::new(s,s,s),  Vec3::new(-s,s,s),
        ];
        let normals = positions.iter().map(|p| p.normalize_or_zero()).collect::<Vec<_>>();
        let tangents = vec![Vec4::new(1.0,0.0,0.0,1.0); positions.len()];
        let uvs = vec![[0.0,0.0]; positions.len()];
        let indices = vec![
            0,1,2, 0,2,3,  4,6,5, 4,7,6,
            0,4,5, 0,5,1,  3,2,6, 3,6,7,
            1,5,6, 1,6,2,  0,3,7, 0,7,4
        ];
        Self { positions, normals, tangents, uvs, indices }
    }
}

pub fn build_meshlets(mesh: &Mesh, max_triangles: usize, max_vertices: usize, material_id: u32) -> Vec<Meshlet> {
    let mut meshlets = Vec::new();
    let mut i = 0usize;

    while i + 2 < mesh.indices.len() {
        let mut unique_vertices = Vec::<u32>::new();
        let mut triangles = Vec::<[u32; 3]>::new();

        while i + 2 < mesh.indices.len() && triangles.len() < max_triangles {
            let tri = [mesh.indices[i], mesh.indices[i + 1], mesh.indices[i + 2]];
            let mut next_unique = unique_vertices.clone();
            for idx in tri {
                if !next_unique.contains(&idx) {
                    next_unique.push(idx);
                }
            }
            if next_unique.len() > max_vertices && !triangles.is_empty() {
                break;
            }
            unique_vertices = next_unique;
            triangles.push(tri);
            i += 3;
        }

        let mut local = Vec::with_capacity(triangles.len());
        for tri in &triangles {
            let a = unique_vertices.iter().position(|v| *v == tri[0]).unwrap() as u32;
            let b = unique_vertices.iter().position(|v| *v == tri[1]).unwrap() as u32;
            let c = unique_vertices.iter().position(|v| *v == tri[2]).unwrap() as u32;
            local.push([a, b, c]);
        }

        let (center, radius) = compute_bounds(mesh, &unique_vertices);
        let (cone_axis, cone_cutoff) = compute_cone(mesh, &triangles);
        let lod_error = radius / (triangles.len().max(1) as f32).sqrt();

        meshlets.push(Meshlet {
            vertex_indices: unique_vertices,
            local_triangles: local,
            bounds_center: center,
            bounds_radius: radius,
            cone_axis,
            cone_cutoff,
            lod_error,
            material_id,
        });
    }

    meshlets
}

fn compute_bounds(mesh: &Mesh, vertices: &[u32]) -> (Vec3, f32) {
    let mut center = Vec3::ZERO;
    for &v in vertices {
        center += mesh.positions[v as usize];
    }
    center /= vertices.len().max(1) as f32;

    let mut radius: f32 = 0.0;
    for &v in vertices {
        radius = radius.max(mesh.positions[v as usize].distance(center));
    }
    (center, radius.max(1e-4))
}

fn compute_cone(mesh: &Mesh, triangles: &[[u32; 3]]) -> (Vec3, f32) {
    let mut avg = Vec3::ZERO;
    let mut normals = Vec::new();

    for tri in triangles {
        let a = mesh.positions[tri[0] as usize];
        let b = mesh.positions[tri[1] as usize];
        let c = mesh.positions[tri[2] as usize];
        let n = safe_normalize((b - a).cross(c - a));
        avg += n;
        normals.push(n);
    }

    let axis = safe_normalize(avg);
    let mut worst = 1.0f32;
    for n in normals {
        worst = worst.min(axis.dot(n));
    }
    (axis, worst)
}

pub fn flatten_meshlets(mesh: &Mesh, meshlets: &[Meshlet]) -> (Vec<[f32; 4]>, Vec<[u32; 4]>, Vec<GpuMeshlet>) {
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    let mut gpu = Vec::new();

    for m in meshlets {
        let vertex_offset = vertices.len() as u32;
        let triangle_offset = triangles.len() as u32;

        for &idx in &m.vertex_indices {
            let p = mesh.positions[idx as usize];
            vertices.push([p.x, p.y, p.z, 1.0]);
        }

        for tri in &m.local_triangles {
            triangles.push([tri[0], tri[1], tri[2], 0]);
        }

        gpu.push(GpuMeshlet {
            vertex_offset,
            vertex_count: m.vertex_indices.len() as u32,
            triangle_offset,
            triangle_count: m.local_triangles.len() as u32,
            bounds_center: m.bounds_center.to_array(),
            bounds_radius: m.bounds_radius,
            cone_axis: m.cone_axis.to_array(),
            cone_cutoff: m.cone_cutoff,
            lod_error: m.lod_error,
            material_id: m.material_id,
            _pad: [0; 2],
        });
    }

    (vertices, triangles, gpu)
}
