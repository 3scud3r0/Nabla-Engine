use glam::{IVec3, Vec3};

#[derive(Clone, Debug)]
pub struct ClipmapLevel {
    pub level: u32,
    pub world_min: Vec3,
    pub cell_size: f32,
    pub dim: IVec3,
    pub intensity: Vec<Vec3>,
    pub validity: Vec<f32>,
}

impl ClipmapLevel {
    pub fn new(level: u32, world_min: Vec3, cell_size: f32, dim: IVec3) -> Self {
        let count = (dim.x * dim.y * dim.z) as usize;
        Self {
            level,
            world_min,
            cell_size,
            dim,
            intensity: vec![Vec3::ZERO; count],
            validity: vec![0.0; count],
        }
    }

    pub fn coord_to_index(&self, c: IVec3) -> Option<usize> {
        if c.x < 0 || c.y < 0 || c.z < 0 || c.x >= self.dim.x || c.y >= self.dim.y || c.z >= self.dim.z {
            return None;
        }
        Some((c.z * self.dim.x * self.dim.y + c.y * self.dim.x + c.x) as usize)
    }

    pub fn world_to_coord(&self, p: Vec3) -> IVec3 {
        let r = (p - self.world_min) / self.cell_size;
        IVec3::new(r.x.floor() as i32, r.y.floor() as i32, r.z.floor() as i32)
    }

    pub fn splat(&mut self, p: Vec3, radiance: Vec3, weight: f32) {
        let c = self.world_to_coord(p);
        if let Some(i) = self.coord_to_index(c) {
            self.intensity[i] += radiance * weight;
            self.validity[i] += weight;
        }
    }

    pub fn sample(&self, p: Vec3) -> Vec3 {
        let c = self.world_to_coord(p);
        self.coord_to_index(c)
            .and_then(|i| {
                let w = self.validity[i];
                if w > 1e-5 { Some(self.intensity[i] / w) } else { None }
            })
            .unwrap_or(Vec3::ZERO)
    }
}

#[derive(Clone, Debug)]
pub struct GiClipmap {
    pub levels: Vec<ClipmapLevel>,
}

impl GiClipmap {
    pub fn default_urban() -> Self {
        let mut levels = Vec::new();
        let mut cell = 0.75;
        for level in 0..4 {
            levels.push(ClipmapLevel::new(level, Vec3::new(-32.0, -4.0, -32.0), cell, IVec3::new(48, 16, 48)));
            cell *= 2.0;
        }
        Self { levels }
    }

    pub fn inject_multires(&mut self, p: Vec3, radiance: Vec3) {
        for (i, level) in self.levels.iter_mut().enumerate() {
            let weight = 1.0 / (1.0 + i as f32);
            level.splat(p, radiance, weight);
        }
    }

    pub fn sample(&self, p: Vec3) -> Vec3 {
        let mut sum = Vec3::ZERO;
        let mut wsum = 0.0;
        for (i, level) in self.levels.iter().enumerate() {
            let w = 1.0 / (1.0 + i as f32);
            sum += level.sample(p) * w;
            wsum += w;
        }
        if wsum > 0.0 { sum / wsum } else { Vec3::ZERO }
    }
}
