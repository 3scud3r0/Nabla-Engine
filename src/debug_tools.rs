use glam::{Vec3, Vec4};

#[derive(Clone, Debug)]
pub struct FrameTimer {
    pub cpu_ms: f32,
    pub gpu_ms: f32,
    pub smoothed_cpu_ms: f32,
    pub smoothed_gpu_ms: f32,
}

impl FrameTimer {
    pub fn new() -> Self {
        Self {
            cpu_ms: 0.0,
            gpu_ms: 0.0,
            smoothed_cpu_ms: 0.0,
            smoothed_gpu_ms: 0.0,
        }
    }

    pub fn update(&mut self, cpu_ms: f32, gpu_ms: f32) {
        self.cpu_ms = cpu_ms;
        self.gpu_ms = gpu_ms;
        self.smoothed_cpu_ms = self.smoothed_cpu_ms * 0.9 + cpu_ms * 0.1;
        self.smoothed_gpu_ms = self.smoothed_gpu_ms * 0.9 + gpu_ms * 0.1;
    }
}

#[derive(Clone, Debug)]
pub struct DebugViewState {
    pub mode: DebugView,
    pub exposure: f32,
    pub overlay_alpha: f32,
    pub freeze_culling: bool,
    pub freeze_history: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebugView {
    Final,
    Depth,
    Normals,
    Albedo,
    Material,
    Motion,
    Meshlets,
    ProbeGrid,
    DiffuseHistory,
    SpecularHistory,
    RestirReservoirs,
}

impl Default for DebugViewState {
    fn default() -> Self {
        Self {
            mode: DebugView::Final,
            exposure: 1.0,
            overlay_alpha: 0.85,
            freeze_culling: false,
            freeze_history: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct DebugAabb {
    pub min: Vec3,
    pub max: Vec3,
    pub color: Vec4,
}

#[derive(Default, Clone, Debug)]
pub struct DebugDrawList {
    pub aabbs: Vec<DebugAabb>,
    pub lines: Vec<(Vec3, Vec3, Vec4)>,
}

impl DebugDrawList {
    pub fn clear(&mut self) {
        self.aabbs.clear();
        self.lines.clear();
    }

    pub fn add_aabb(&mut self, min: Vec3, max: Vec3, color: Vec4) {
        self.aabbs.push(DebugAabb { min, max, color });
    }

    pub fn add_line(&mut self, a: Vec3, b: Vec3, color: Vec4) {
        self.lines.push((a, b, color));
    }
}
