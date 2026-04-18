use glam::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct Reservoir {
    pub sample_position: Vec3,
    pub sample_radiance: Vec3,
    pub target_pdf: f32,
    pub weight_sum: f32,
    pub stream_length: u32,
    pub selected: bool,
}

impl Default for Reservoir {
    fn default() -> Self {
        Self {
            sample_position: Vec3::ZERO,
            sample_radiance: Vec3::ZERO,
            target_pdf: 0.0,
            weight_sum: 0.0,
            stream_length: 0,
            selected: false,
        }
    }
}

impl Reservoir {
    pub fn update(&mut self, position: Vec3, radiance: Vec3, target_pdf: f32, source_pdf: f32, xi: f32) {
        let weight = target_pdf / source_pdf.max(1e-8);
        self.stream_length = self.stream_length.saturating_add(1);
        self.weight_sum += weight;
        let threshold = if self.weight_sum > 0.0 { weight / self.weight_sum } else { 0.0 };
        if xi < threshold {
            self.sample_position = position;
            self.sample_radiance = radiance;
            self.target_pdf = target_pdf;
            self.selected = true;
        }
    }

    pub fn final_weight(&self) -> f32 {
        if self.selected && self.target_pdf > 1e-8 && self.stream_length > 0 {
            self.weight_sum / (self.target_pdf * self.stream_length as f32)
        } else {
            0.0
        }
    }
}

#[derive(Clone, Debug)]
pub struct RestirHistory {
    pub diffuse: Vec<Reservoir>,
    pub specular: Vec<Reservoir>,
    pub width: u32,
    pub height: u32,
}

impl RestirHistory {
    pub fn new(width: u32, height: u32) -> Self {
        let len = (width * height) as usize;
        Self {
            diffuse: vec![Reservoir::default(); len],
            specular: vec![Reservoir::default(); len],
            width,
            height,
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if self.width == width && self.height == height {
            return;
        }
        *self = Self::new(width, height);
    }
}
