use glam::{Mat4, Vec2, Vec3, Vec4};

#[derive(Clone, Debug, Default)]
pub struct ReprojectionStats {
    pub valid_pixels: u64,
    pub rejected_pixels: u64,
    pub disoccluded_pixels: u64,
}

pub fn project(world: Vec3, view_proj: Mat4, viewport: Vec2) -> Option<Vec2> {
    let clip = view_proj * Vec4::new(world.x, world.y, world.z, 1.0);
    if clip.w.abs() < 1e-6 {
        return None;
    }
    let ndc = clip / clip.w;
    if ndc.z < -0.25 || ndc.z > 1.25 {
        return None;
    }
    Some(Vec2::new((ndc.x * 0.5 + 0.5) * viewport.x, (1.0 - (ndc.y * 0.5 + 0.5)) * viewport.y))
}

pub fn reproject_world_position(
    world: Vec3,
    prev_view_proj: Mat4,
    viewport: Vec2,
    prev_depth: f32,
    normal_similarity: f32,
    depth_threshold: f32,
) -> (Option<Vec2>, bool) {
    let uv = project(world, prev_view_proj, viewport);
    let valid = prev_depth.is_finite() && normal_similarity > 0.8 && depth_threshold < 0.02;
    (uv, valid)
}

pub fn history_clamp(current: Vec3, mean: Vec3, sigma: Vec3, k: f32) -> Vec3 {
    let lo = mean - sigma * k;
    let hi = mean + sigma * k;
    current.clamp(lo, hi)
}

pub fn blend_history(current: Vec3, history: Vec3, alpha: f32) -> Vec3 {
    history * alpha + current * (1.0 - alpha)
}
