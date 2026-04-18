use glam::Vec3;

#[derive(Clone, Copy, Debug, Default)]
pub struct ProbeIrradianceCell {
    pub radiance: Vec3,
    pub variance: f32,
    pub confidence: f32,
}

#[derive(Clone, Debug)]
pub struct ProbeGrid {
    pub dim: [u32; 3],
    pub world_min: Vec3,
    pub world_max: Vec3,
    pub cells: Vec<ProbeIrradianceCell>,
}

impl ProbeGrid {
    pub fn new(dim: [u32; 3], world_min: Vec3, world_max: Vec3) -> Self {
        let count = (dim[0] * dim[1] * dim[2]) as usize;
        Self {
            dim,
            world_min,
            world_max,
            cells: vec![ProbeIrradianceCell::default(); count],
        }
    }

    pub fn index(&self, x: u32, y: u32, z: u32) -> usize {
        (z * self.dim[0] * self.dim[1] + y * self.dim[0] + x) as usize
    }

    pub fn inject(&mut self, x: u32, y: u32, z: u32, radiance: Vec3, alpha: f32) {
        let idx = self.index(x.min(self.dim[0] - 1), y.min(self.dim[1] - 1), z.min(self.dim[2] - 1));
        let cell = &mut self.cells[idx];
        cell.radiance = cell.radiance.lerp(radiance, alpha);
        cell.variance = cell.variance * 0.95 + radiance.length_squared() * 0.05;
        cell.confidence = (cell.confidence + alpha).min(1.0);
    }

    pub fn world_to_grid(&self, p: Vec3) -> [u32; 3] {
        let size = self.world_max - self.world_min;
        let uvw = ((p - self.world_min) / size.max(Vec3::splat(1e-4))).clamp(Vec3::ZERO, Vec3::ONE);
        [
            (uvw.x * (self.dim[0] - 1) as f32) as u32,
            (uvw.y * (self.dim[1] - 1) as f32) as u32,
            (uvw.z * (self.dim[2] - 1) as f32) as u32,
        ]
    }
}
