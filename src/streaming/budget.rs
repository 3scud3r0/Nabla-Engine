use std::collections::VecDeque;

#[derive(Clone, Debug)]
pub struct StreamingBudget {
    pub max_bytes_per_frame: u64,
    pub max_texture_pages_per_frame: u32,
    pub max_meshlets_per_frame: u32,
    pub residency_headroom_mb: u64,
}

impl Default for StreamingBudget {
    fn default() -> Self {
        Self {
            max_bytes_per_frame: 32 * 1024 * 1024,
            max_texture_pages_per_frame: 128,
            max_meshlets_per_frame: 4096,
            residency_headroom_mb: 512,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct StreamingFrameStats {
    pub uploaded_bytes: u64,
    pub uploaded_texture_pages: u32,
    pub uploaded_meshlets: u32,
    pub evicted_bytes: u64,
}

#[derive(Default)]
pub struct BudgetController {
    pub budget: StreamingBudget,
    history: VecDeque<StreamingFrameStats>,
}

impl BudgetController {
    pub fn new(budget: StreamingBudget) -> Self {
        Self { budget, history: VecDeque::new() }
    }

    pub fn begin_frame(&self) -> StreamingFrameStats {
        StreamingFrameStats::default()
    }

    pub fn record_frame(&mut self, stats: StreamingFrameStats) {
        self.history.push_back(stats);
        while self.history.len() > 120 {
            self.history.pop_front();
        }
    }

    pub fn can_upload_bytes(&self, current: &StreamingFrameStats, bytes: u64) -> bool {
        current.uploaded_bytes + bytes <= self.budget.max_bytes_per_frame
    }

    pub fn can_upload_texture_page(&self, current: &StreamingFrameStats) -> bool {
        current.uploaded_texture_pages + 1 <= self.budget.max_texture_pages_per_frame
    }

    pub fn can_upload_meshlets(&self, current: &StreamingFrameStats, count: u32) -> bool {
        current.uploaded_meshlets + count <= self.budget.max_meshlets_per_frame
    }

    pub fn average_uploaded_mb(&self) -> f64 {
        if self.history.is_empty() {
            return 0.0;
        }
        let sum: u64 = self.history.iter().map(|h| h.uploaded_bytes).sum();
        sum as f64 / self.history.len() as f64 / (1024.0 * 1024.0)
    }
}
