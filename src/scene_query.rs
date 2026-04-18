use glam::{Mat4, Vec3, Vec4};

use crate::{scene::Scene, scene_graph::SceneGraph};

#[derive(Clone, Debug)]
pub struct SceneBounds {
    pub min: Vec3,
    pub max: Vec3,
}

#[derive(Clone, Debug)]
pub struct PickHit {
    pub entity_index: usize,
    pub distance: f32,
    pub local_position: Vec3,
}

pub fn scene_bounds(scene: &Scene) -> SceneBounds {
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for entity in &scene.entities {
        let p = entity.transform.transform_point3(Vec3::ZERO);
        min = min.min(p - Vec3::splat(1.0));
        max = max.max(p + Vec3::splat(1.0));
    }
    SceneBounds { min, max }
}

pub fn frustum_cull_scene(scene: &Scene, view_proj: Mat4) -> Vec<usize> {
    let mut visible = Vec::new();
    for (i, entity) in scene.entities.iter().enumerate() {
        let p = entity.transform.transform_point3(Vec3::ZERO);
        let clip = view_proj * Vec4::new(p.x, p.y, p.z, 1.0);
        if clip.w.abs() > 1e-5 {
            let ndc = clip / clip.w;
            if ndc.x.abs() <= 1.25 && ndc.y.abs() <= 1.25 && ndc.z >= -0.25 && ndc.z <= 1.25 {
                visible.push(i);
            }
        }
    }
    visible
}

pub fn ray_pick(scene: &Scene, ray_origin: Vec3, ray_dir: Vec3) -> Option<PickHit> {
    let mut best: Option<PickHit> = None;
    for (i, entity) in scene.entities.iter().enumerate() {
        let inv = entity.transform.inverse();
        let ro = inv.transform_point3(ray_origin);
        let rd = inv.transform_vector3(ray_dir).normalize_or_zero();
        if let Some(t) = ray_aabb_unit(ro, rd) {
            let pos = ro + rd * t;
            let hit = PickHit {
                entity_index: i,
                distance: t,
                local_position: pos,
            };
            if best.as_ref().map(|h| t < h.distance).unwrap_or(true) {
                best = Some(hit);
            }
        }
    }
    best
}

fn ray_aabb_unit(ro: Vec3, rd: Vec3) -> Option<f32> {
    let min = Vec3::splat(-1.0);
    let max = Vec3::splat(1.0);
    let inv = Vec3::new(
        if rd.x.abs() < 1e-6 { 1e6 } else { 1.0 / rd.x },
        if rd.y.abs() < 1e-6 { 1e6 } else { 1.0 / rd.y },
        if rd.z.abs() < 1e-6 { 1e6 } else { 1.0 / rd.z },
    );
    let t0 = (min - ro) * inv;
    let t1 = (max - ro) * inv;
    let tmin = t0.min(t1).max_element();
    let tmax = t0.max(t1).min_element();
    if tmax >= tmin.max(0.0) { Some(tmin.max(0.0)) } else { None }
}

pub fn propagate_graph_visibility(graph: &mut SceneGraph, visible_entities: &[usize]) {
    let visible_set: std::collections::HashSet<usize> = visible_entities.iter().copied().collect();
    for node in graph.nodes.values_mut() {
        node.visible = node.entity_index.map(|i| visible_set.contains(&i)).unwrap_or(true);
    }
}
