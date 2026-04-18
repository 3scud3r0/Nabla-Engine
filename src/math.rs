use glam::{Mat4, Vec3, Vec4};

#[inline]
pub fn luminance(rgb: Vec3) -> f32 {
    0.2126 * rgb.x + 0.7152 * rgb.y + 0.0722 * rgb.z
}

#[inline]
pub fn safe_normalize(v: Vec3) -> Vec3 {
    let len = v.length();
    if len > 1e-8 { v / len } else { Vec3::ZERO }
}

#[inline]
pub fn project_point(view_proj: Mat4, p: Vec3) -> Vec3 {
    let clip = view_proj * Vec4::new(p.x, p.y, p.z, 1.0);
    let ndc = clip.truncate() / clip.w.max(1e-6);
    Vec3::new(ndc.x, ndc.y, ndc.z)
}

#[inline]
pub fn ndc_to_uv(ndc: Vec3) -> glam::Vec2 {
    glam::Vec2::new(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5)
}
