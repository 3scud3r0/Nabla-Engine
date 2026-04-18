use glam::{Mat4, Vec3};

use crate::meshlet::GpuMeshlet;
use crate::scene::GpuInstance;

#[derive(Clone, Copy, Debug)]
pub struct VisibilityResult {
    pub instance: u32,
    pub meshlet: u32,
    pub lod: u32,
}

pub fn conservative_meshlet_visible(view_proj: Mat4, instance: &GpuInstance, meshlet: &GpuMeshlet) -> bool {
    let center_local = Vec3::from_array(meshlet.bounds_center);
    let center_world = (Mat4::from_cols_array_2d(&instance.transform) * center_local.extend(1.0)).truncate();
    let clip = view_proj * center_world.extend(1.0);
    if clip.w <= 1e-5 {
        return false;
    }
    let ndc = clip.truncate() / clip.w;
    let radius = meshlet.bounds_radius / clip.w.abs().max(1e-4);
    ndc.x + radius >= -1.2
        && ndc.x - radius <= 1.2
        && ndc.y + radius >= -1.2
        && ndc.y - radius <= 1.2
        && ndc.z >= -1.0 - radius
        && ndc.z <= 1.0 + radius
}
