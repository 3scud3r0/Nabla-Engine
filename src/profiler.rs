use std::{collections::BTreeMap, time::{Duration, Instant}};

#[derive(Clone, Debug, Default)]
pub struct ScopeRecord {
    pub name: String,
    pub cpu_ms: f64,
    pub avg_cpu_ms: f64,
    pub max_cpu_ms: f64,
    pub call_count: u64,
}

#[derive(Clone, Debug, Default)]
pub struct GpuMarkerRecord {
    pub name: String,
    pub estimated_gpu_ms: f64,
    pub smoothed_gpu_ms: f64,
}

#[derive(Clone, Debug, Default)]
pub struct FrameProfile {
    pub scopes: BTreeMap<String, ScopeRecord>,
    pub gpu_markers: BTreeMap<String, GpuMarkerRecord>,
    pub frame_index: u64,
    pub frame_cpu_ms: f64,
    pub avg_frame_cpu_ms: f64,
}

#[derive(Default)]
pub struct Profiler {
    frame_start: Option<Instant>,
    active_scopes: Vec<(String, Instant)>,
    pub history: Vec<FrameProfile>,
    current: FrameProfile,
    smoothed_frame_cpu_ms: f64,
}

impl Profiler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn begin_frame(&mut self, frame_index: u64) {
        self.frame_start = Some(Instant::now());
        self.active_scopes.clear();
        self.current = FrameProfile {
            frame_index,
            ..Default::default()
        };
    }

    pub fn end_frame(&mut self) {
        let elapsed = self.frame_start.take().map(|t| t.elapsed()).unwrap_or_default();
        self.current.frame_cpu_ms = elapsed.as_secs_f64() * 1000.0;
        self.smoothed_frame_cpu_ms = if self.smoothed_frame_cpu_ms == 0.0 {
            self.current.frame_cpu_ms
        } else {
            self.smoothed_frame_cpu_ms * 0.92 + self.current.frame_cpu_ms * 0.08
        };
        self.current.avg_frame_cpu_ms = self.smoothed_frame_cpu_ms;
        self.history.push(self.current.clone());
        if self.history.len() > 240 {
            self.history.remove(0);
        }
    }

    pub fn begin_scope(&mut self, name: impl Into<String>) {
        self.active_scopes.push((name.into(), Instant::now()));
    }

    pub fn end_scope(&mut self) {
        if let Some((name, start)) = self.active_scopes.pop() {
            let dt_ms = start.elapsed().as_secs_f64() * 1000.0;
            let entry = self.current.scopes.entry(name.clone()).or_insert_with(|| ScopeRecord {
                name,
                ..Default::default()
            });
            entry.cpu_ms += dt_ms;
            entry.call_count += 1;
            entry.max_cpu_ms = entry.max_cpu_ms.max(dt_ms);
            entry.avg_cpu_ms = if entry.avg_cpu_ms == 0.0 {
                dt_ms
            } else {
                entry.avg_cpu_ms * 0.9 + dt_ms * 0.1
            };
        }
    }

    pub fn add_gpu_marker_estimate(&mut self, name: impl Into<String>, gpu_ms: f64) {
        let name = name.into();
        let entry = self.current.gpu_markers.entry(name.clone()).or_insert_with(|| GpuMarkerRecord {
            name,
            ..Default::default()
        });
        entry.estimated_gpu_ms = gpu_ms;
        entry.smoothed_gpu_ms = if entry.smoothed_gpu_ms == 0.0 {
            gpu_ms
        } else {
            entry.smoothed_gpu_ms * 0.85 + gpu_ms * 0.15
        };
    }

    pub fn latest_metrics(&self) -> BTreeMap<String, f64> {
        let mut out = BTreeMap::new();
        if let Some(last) = self.history.last() {
            out.insert("frame_cpu_ms".into(), last.frame_cpu_ms);
            out.insert("avg_frame_cpu_ms".into(), last.avg_frame_cpu_ms);
            for (name, scope) in &last.scopes {
                out.insert(format!("scope::{name}::cpu_ms"), scope.cpu_ms);
                out.insert(format!("scope::{name}::avg_ms"), scope.avg_cpu_ms);
            }
            for (name, marker) in &last.gpu_markers {
                out.insert(format!("gpu::{name}::ms"), marker.estimated_gpu_ms);
                out.insert(format!("gpu::{name}::smooth_ms"), marker.smoothed_gpu_ms);
            }
        }
        out
    }

    pub fn summary_table(&self) -> String {
        let Some(last) = self.history.last() else {
            return "no profiler data".into();
        };
        let mut out = String::new();
        out.push_str(&format!("frame {} | cpu {:.2} ms | avg {:.2} ms\n", last.frame_index, last.frame_cpu_ms, last.avg_frame_cpu_ms));
        out.push_str("--- scopes ---\n");
        for scope in last.scopes.values() {
            out.push_str(&format!("{:24} {:8.3} ms avg {:8.3} max {:8.3} calls {}\n",
                scope.name, scope.cpu_ms, scope.avg_cpu_ms, scope.max_cpu_ms, scope.call_count));
        }
        out.push_str("--- gpu estimates ---\n");
        for marker in last.gpu_markers.values() {
            out.push_str(&format!("{:24} {:8.3} ms smooth {:8.3}\n", marker.name, marker.estimated_gpu_ms, marker.smoothed_gpu_ms));
        }
        out
    }
}

pub struct CpuScope<'a> {
    profiler: &'a mut Profiler,
}

impl<'a> CpuScope<'a> {
    pub fn new(profiler: &'a mut Profiler, name: impl Into<String>) -> Self {
        profiler.begin_scope(name);
        Self { profiler }
    }
}

impl<'a> Drop for CpuScope<'a> {
    fn drop(&mut self) {
        self.profiler.end_scope();
    }
}

pub fn sleep_to_target_frame(start: Instant, target: Duration) {
    let elapsed = start.elapsed();
    if elapsed < target {
        std::thread::sleep(target - elapsed);
    }
}
