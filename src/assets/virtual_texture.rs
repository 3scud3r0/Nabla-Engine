use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VirtualPageId {
    pub texture_id: u32,
    pub mip: u16,
    pub x: u16,
    pub y: u16,
    pub layer: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PhysicalPageId(pub u32);

#[derive(Clone, Debug)]
pub struct PageMapping {
    pub virtual_page: VirtualPageId,
    pub physical_page: PhysicalPageId,
    pub last_used_frame: u64,
    pub residents: u32,
}

#[derive(Default)]
pub struct VirtualTexturePageTable {
    pub mappings: HashMap<VirtualPageId, PageMapping>,
    pub free_physical: Vec<PhysicalPageId>,
    pub requested_this_frame: HashSet<VirtualPageId>,
    pub feedback_buffer_readback: Vec<VirtualPageId>,
}

impl VirtualTexturePageTable {
    pub fn with_capacity(capacity: u32) -> Self {
        let mut free = Vec::new();
        for id in 0..capacity {
            free.push(PhysicalPageId(id));
        }
        Self {
            mappings: HashMap::new(),
            free_physical: free,
            requested_this_frame: HashSet::new(),
            feedback_buffer_readback: Vec::new(),
        }
    }

    pub fn touch_feedback(&mut self, page: VirtualPageId) {
        self.requested_this_frame.insert(page);
        self.feedback_buffer_readback.push(page);
    }

    pub fn resolve_requests(&mut self, frame_index: u64, max_pages: usize) -> Vec<(VirtualPageId, PhysicalPageId)> {
        let mut out = Vec::new();
        let mut requests = self.requested_this_frame.drain().collect::<Vec<_>>();
        requests.sort_by_key(|p| (p.mip, p.texture_id));

        for page in requests.into_iter().take(max_pages) {
            if let Some(mapping) = self.mappings.get_mut(&page) {
                mapping.last_used_frame = frame_index;
                mapping.residents = mapping.residents.saturating_add(1);
                continue;
            }
            if let Some(physical) = self.free_physical.pop() {
                self.mappings.insert(
                    page,
                    PageMapping {
                        virtual_page: page,
                        physical_page: physical,
                        last_used_frame: frame_index,
                        residents: 1,
                    },
                );
                out.push((page, physical));
            }
        }
        out
    }

    pub fn evict_oldest(&mut self, frame_index: u64, max_age: u64) -> Vec<PhysicalPageId> {
        let evict = self
            .mappings
            .values()
            .filter(|m| frame_index.saturating_sub(m.last_used_frame) > max_age)
            .map(|m| m.virtual_page)
            .collect::<Vec<_>>();

        let mut freed = Vec::new();
        for page in evict {
            if let Some(mapping) = self.mappings.remove(&page) {
                freed.push(mapping.physical_page);
                self.free_physical.push(mapping.physical_page);
            }
        }
        freed
    }
}
