use std::collections::{HashMap, HashSet};

use crate::assets::AssetId;

#[derive(Clone, Debug, Default)]
pub struct ResidencyStats {
    pub resident_meshlets: u32,
    pub resident_texture_pages: u32,
    pub resident_bytes: u64,
    pub evicted_assets: u32,
}

#[derive(Default)]
pub struct ResidencyManager {
    pub meshlets: HashSet<(AssetId, u32)>,
    pub texture_pages: HashSet<(AssetId, u32)>,
    pub bytes_per_asset: HashMap<AssetId, u64>,
    pub total_bytes: u64,
}

impl ResidencyManager {
    pub fn mark_meshlet(&mut self, asset: AssetId, meshlet: u32, bytes: u64) {
        if self.meshlets.insert((asset, meshlet)) {
            self.total_bytes += bytes;
            *self.bytes_per_asset.entry(asset).or_default() += bytes;
        }
    }

    pub fn mark_texture_page(&mut self, asset: AssetId, page: u32, bytes: u64) {
        if self.texture_pages.insert((asset, page)) {
            self.total_bytes += bytes;
            *self.bytes_per_asset.entry(asset).or_default() += bytes;
        }
    }

    pub fn evict_asset(&mut self, asset: AssetId) -> u64 {
        self.meshlets.retain(|(a, _)| *a != asset);
        self.texture_pages.retain(|(a, _)| *a != asset);
        let freed = self.bytes_per_asset.remove(&asset).unwrap_or(0);
        self.total_bytes = self.total_bytes.saturating_sub(freed);
        freed
    }

    pub fn stats(&self) -> ResidencyStats {
        ResidencyStats {
            resident_meshlets: self.meshlets.len() as u32,
            resident_texture_pages: self.texture_pages.len() as u32,
            resident_bytes: self.total_bytes,
            evicted_assets: 0,
        }
    }
}
