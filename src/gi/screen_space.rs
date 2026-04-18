use glam::{Vec2, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct ScreenProbe {
    pub pixel: [u32; 2],
    pub uv: Vec2,
    pub normal: Vec3,
    pub depth: f32,
    pub roughness: f32,
}

#[derive(Clone, Debug, Default)]
pub struct ScreenProbeSet {
    pub stride: u32,
    pub probes: Vec<ScreenProbe>,
}

impl ScreenProbeSet {
    pub fn regenerate(&mut self, width: u32, height: u32, stride: u32) {
        self.stride = stride.max(1);
        self.probes.clear();
        let step = self.stride as usize;
        for y in (0..height as usize).step_by(step) {
            for x in (0..width as usize).step_by(step) {
                self.probes.push(ScreenProbe {
                    pixel: [x as u32, y as u32],
                    uv: Vec2::new(x as f32 / width.max(1) as f32, y as f32 / height.max(1) as f32),
                    normal: Vec3::Y,
                    depth: 1.0,
                    roughness: 0.5,
                });
            }
        }
    }
}
