use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;

use crate::assets::{AssetId, AssetKey, AssetKind};

#[derive(Clone, Debug)]
pub struct UploadBudget {
    pub bytes_per_frame: u64,
    pub meshlets_per_frame: u32,
    pub texture_pages_per_frame: u32,
}

#[derive(Clone, Debug)]
pub struct UploadCommand {
    pub asset: AssetId,
    pub key: AssetKey,
    pub source: PathBuf,
    pub priority: f32,
    pub bytes: u64,
}

#[derive(Clone, Debug)]
pub struct AssetRecord {
    pub id: AssetId,
    pub key: AssetKey,
    pub resident: bool,
    pub bytes: u64,
    pub last_touched_frame: u64,
    pub priority: f32,
}

#[derive(Default)]
pub struct AssetStreamer {
    next_id: u64,
    pub assets: HashMap<AssetKey, AssetRecord>,
    pub pending: VecDeque<UploadCommand>,
    pub completed: VecDeque<AssetId>,
    pub frame_index: u64,
}

impl AssetStreamer {
    pub fn register(&mut self, key: AssetKey, bytes: u64) -> AssetId {
        if let Some(existing) = self.assets.get(&key) {
            return existing.id;
        }
        self.next_id += 1;
        let id = AssetId(self.next_id);
        self.assets.insert(
            key.clone(),
            AssetRecord {
                id,
                key,
                resident: false,
                bytes,
                last_touched_frame: 0,
                priority: 0.0,
            },
        );
        id
    }

    pub fn touch(&mut self, key: &AssetKey, priority: f32) {
        if let Some(record) = self.assets.get_mut(key) {
            record.last_touched_frame = self.frame_index;
            record.priority = record.priority.max(priority);
        }
    }

    pub fn queue_load(&mut self, key: AssetKey, source: PathBuf, estimated_bytes: u64, priority: f32) {
        let id = self.register(key.clone(), estimated_bytes);
        self.pending.push_back(UploadCommand {
            asset: id,
            key,
            source,
            priority,
            bytes: estimated_bytes,
        });
    }

    pub fn drain_frame(&mut self, budget: &UploadBudget) -> Vec<UploadCommand> {
        self.frame_index += 1;

        let mut selected = Vec::new();
        let mut used_bytes = 0u64;
        let mut used_meshlets = 0u32;
        let mut used_texture_pages = 0u32;

        let mut pending = self.pending.drain(..).collect::<Vec<_>>();
        pending.sort_by(|a, b| b.priority.total_cmp(&a.priority));

        for cmd in pending {
            let kind_weight = match cmd.key.kind {
                AssetKind::Mesh => 1u32,
                AssetKind::Texture => 4u32,
                AssetKind::Material => 0u32,
                AssetKind::Scene => 0u32,
                AssetKind::Shader => 0u32,
            };

            let would_use_bytes = used_bytes + cmd.bytes;
            let would_use_meshlets = used_meshlets + kind_weight * 64;
            let would_use_pages = used_texture_pages + if matches!(cmd.key.kind, AssetKind::Texture) { 1 } else { 0 };

            if would_use_bytes <= budget.bytes_per_frame
                && would_use_meshlets <= budget.meshlets_per_frame
                && would_use_pages <= budget.texture_pages_per_frame
            {
                used_bytes = would_use_bytes;
                used_meshlets = would_use_meshlets;
                used_texture_pages = would_use_pages;
                selected.push(cmd);
            } else {
                self.pending.push_back(cmd);
            }
        }

        selected
    }

    pub fn mark_resident(&mut self, id: AssetId) {
        for record in self.assets.values_mut() {
            if record.id == id {
                record.resident = true;
                record.last_touched_frame = self.frame_index;
            }
        }
        self.completed.push_back(id);
    }

    pub fn eviction_candidates(&self, max_age: u64) -> Vec<AssetId> {
        self.assets
            .values()
            .filter(|r| r.resident && self.frame_index.saturating_sub(r.last_touched_frame) > max_age)
            .map(|r| r.id)
            .collect()
    }
}
