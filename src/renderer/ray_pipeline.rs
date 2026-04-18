use glam::Vec3;

use crate::{gi::{clipmap::GiClipmap, reprojection::history_clamp}, scene::Scene};

#[derive(Clone, Debug)]
pub struct RaySample {
    pub origin: Vec3,
    pub direction: Vec3,
    pub throughput: Vec3,
    pub radiance: Vec3,
    pub bounce: u32,
}

#[derive(Clone, Debug, Default)]
pub struct RayPipelineStats {
    pub traced_rays: u64,
    pub shadow_rays: u64,
    pub hit_lights: u64,
    pub terminated_by_rr: u64,
}

#[derive(Default)]
pub struct CpuReferenceRayPipeline {
    pub stats: RayPipelineStats,
}

impl CpuReferenceRayPipeline {
    pub fn trace_preview(&mut self, scene: &Scene, clipmap: &GiClipmap, rays: &mut [RaySample], max_bounces: u32) {
        let _ = scene;
        for ray in rays.iter_mut() {
            for bounce in 0..max_bounces {
                self.stats.traced_rays += 1;
                ray.bounce = bounce;
                let probe = clipmap.sample(ray.origin + ray.direction * 1.5);
                let lambert = ray.direction.dot(Vec3::Y).abs();
                let contrib = probe * lambert * ray.throughput;
                ray.radiance += contrib;
                ray.throughput *= Vec3::splat(0.65);
                if ray.throughput.max_element() < 0.03 {
                    self.stats.terminated_by_rr += 1;
                    break;
                }
                ray.origin += ray.direction * 1.2;
                ray.direction = (ray.direction + Vec3::new(0.17, 0.31, 0.11)).normalize_or_zero();
            }
            let mean = ray.radiance * 0.9;
            let sigma = ray.radiance.abs() * 0.2 + Vec3::splat(0.01);
            ray.radiance = history_clamp(ray.radiance, mean, sigma, 1.5);
        }
    }
}
