use std::{fmt, path::Path};

use anyhow::{bail, Result};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, Serialize, Deserialize)]
pub struct PackedVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub tangent: [f32; 4],
    pub uv0: [f32; 2],
    pub uv1: [f32; 2],
    pub color: [f32; 4],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MeshLodHeader {
    pub lod_index: u32,
    pub vertex_offset: u32,
    pub vertex_count: u32,
    pub index_offset: u32,
    pub index_count: u32,
    pub meshlet_offset: u32,
    pub meshlet_count: u32,
    pub error_metric: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MeshClusterHeader {
    pub first_triangle: u32,
    pub triangle_count: u32,
    pub first_vertex: u32,
    pub vertex_count: u32,
    pub sphere: [f32; 4],
    pub cone_axis_cutoff: [f32; 4],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MeshArchive {
    pub name: String,
    pub vertices: Vec<PackedVertex>,
    pub indices: Vec<u32>,
    pub lods: Vec<MeshLodHeader>,
    pub clusters: Vec<MeshClusterHeader>,
}

impl MeshArchive {
    pub fn validate(&self) -> Result<()> {
        if self.vertices.is_empty() {
            bail!("mesh archive sem vértices");
        }
        if self.indices.is_empty() {
            bail!("mesh archive sem índices");
        }
        for lod in &self.lods {
            let v_end = lod.vertex_offset + lod.vertex_count;
            let i_end = lod.index_offset + lod.index_count;
            if v_end as usize > self.vertices.len() || i_end as usize > self.indices.len() {
                bail!("LOD fora do range do archive");
            }
        }
        Ok(())
    }

    pub fn aabb(&self) -> (Vec3, Vec3) {
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for v in &self.vertices {
            let p = Vec3::from_array(v.position);
            min = min.min(p);
            max = max.max(p);
        }
        (min, max)
    }

    pub fn infer_lod_errors(&mut self) {
        let (min, max) = self.aabb();
        let diag = (max - min).length().max(1e-5);
        for lod in &mut self.lods {
            lod.error_metric = diag / (lod.vertex_count.max(1) as f32).sqrt();
        }
    }

    pub fn procedural_cube(name: &str) -> Self {
        let positions = [
            Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, -1.0), Vec3::new(-1.0, 1.0, -1.0),
            Vec3::new(-1.0, -1.0, 1.0), Vec3::new(1.0, -1.0, 1.0), Vec3::new(1.0, 1.0, 1.0), Vec3::new(-1.0, 1.0, 1.0),
        ];
        let vertices = positions.iter().map(|p| PackedVertex {
            position: p.to_array(),
            normal: p.normalize_or_zero().to_array(),
            tangent: [1.0, 0.0, 0.0, 1.0],
            uv0: [0.0, 0.0],
            uv1: [0.0, 0.0],
            color: [1.0, 1.0, 1.0, 1.0],
        }).collect::<Vec<_>>();
        let indices = vec![
            0,1,2, 0,2,3,
            4,6,5, 4,7,6,
            0,4,5, 0,5,1,
            1,5,6, 1,6,2,
            2,6,7, 2,7,3,
            3,7,4, 3,4,0,
        ];
        let lods = vec![MeshLodHeader {
            lod_index: 0,
            vertex_offset: 0,
            vertex_count: vertices.len() as u32,
            index_offset: 0,
            index_count: indices.len() as u32,
            meshlet_offset: 0,
            meshlet_count: 1,
            error_metric: 0.0,
        }];
        let clusters = vec![MeshClusterHeader {
            first_triangle: 0,
            triangle_count: (indices.len() / 3) as u32,
            first_vertex: 0,
            vertex_count: vertices.len() as u32,
            sphere: [0.0, 0.0, 0.0, 1.75],
            cone_axis_cutoff: [0.0, 1.0, 0.0, -1.0],
        }];
        Self { name: name.into(), vertices, indices, lods, clusters }
    }
}

impl fmt::Display for MeshArchive {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MeshArchive({}, verts={}, idx={}, lods={}, clusters={})",
            self.name, self.vertices.len(), self.indices.len(), self.lods.len(), self.clusters.len())
    }
}

pub fn guess_mesh_format(path: impl AsRef<Path>) -> &'static str {
    match path.as_ref().extension().and_then(|e| e.to_str()).unwrap_or_default() {
        "obj" => "obj",
        "gltf" | "glb" => "gltf",
        "mesh" | "binmesh" => "custom",
        _ => "unknown",
    }
}

pub fn build_fullscreen_quad() -> [PackedVertex; 4] {
    [
        PackedVertex { position: [-1.0, -1.0, 0.0], normal: [0.0, 0.0, 1.0], tangent: [1.0, 0.0, 0.0, 1.0], uv0: [0.0, 0.0], uv1: [0.0, 0.0], color: [1.0; 4] },
        PackedVertex { position: [1.0, -1.0, 0.0], normal: [0.0, 0.0, 1.0], tangent: [1.0, 0.0, 0.0, 1.0], uv0: [1.0, 0.0], uv1: [1.0, 0.0], color: [1.0; 4] },
        PackedVertex { position: [1.0, 1.0, 0.0], normal: [0.0, 0.0, 1.0], tangent: [1.0, 0.0, 0.0, 1.0], uv0: [1.0, 1.0], uv1: [1.0, 1.0], color: [1.0; 4] },
        PackedVertex { position: [-1.0, 1.0, 0.0], normal: [0.0, 0.0, 1.0], tangent: [1.0, 0.0, 0.0, 1.0], uv0: [0.0, 1.0], uv1: [0.0, 1.0], color: [1.0; 4] },
    ]
}

pub fn build_planar_uvs(positions: &[Vec3]) -> Vec<[f32; 2]> {
    positions.iter().map(|p| Vec2::new(p.x, p.z).to_array()).collect()
}
