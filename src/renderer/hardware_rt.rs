use crate::renderer::gpu::GpuContext;

#[derive(Clone, Debug, Default)]
pub struct HardwareRtStats {
    pub executed_frames: u64,
    pub skipped_frames: u64,
}

pub struct HardwareRayTracingPass {
    enabled: bool,
    stats: HardwareRtStats,
}

impl HardwareRayTracingPass {
    pub fn new(ctx: &GpuContext) -> Self {
        let enabled = ctx
            .features
            .contains(wgpu::Features::EXPERIMENTAL_RAY_QUERY);
        Self {
            enabled,
            stats: HardwareRtStats::default(),
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn stats(&self) -> &HardwareRtStats {
        &self.stats
    }

    pub fn execute(&mut self) {
        if self.enabled {
            self.stats.executed_frames = self.stats.executed_frames.saturating_add(1);
        } else {
            self.stats.skipped_frames = self.stats.skipped_frames.saturating_add(1);
        }
    }
}
