use std::{collections::{HashMap, VecDeque}, path::PathBuf};

#[derive(Clone, Debug)]
pub struct CacheEntry {
    pub key: PathBuf,
    pub size_bytes: u64,
    pub last_used_frame: u64,
    pub pinned: bool,
}

#[derive(Clone, Debug, Default)]
pub struct CacheStats {
    pub resident_bytes: u64,
    pub resident_items: usize,
    pub evicted_items: u64,
    pub hits: u64,
    pub misses: u64,
}

pub struct StreamingCache {
    pub limit_bytes: u64,
    pub stats: CacheStats,
    entries: HashMap<PathBuf, CacheEntry>,
    lru: VecDeque<PathBuf>,
}

impl StreamingCache {
    pub fn new(limit_bytes: u64) -> Self {
        Self {
            limit_bytes,
            stats: CacheStats::default(),
            entries: HashMap::new(),
            lru: VecDeque::new(),
        }
    }

    pub fn touch(&mut self, key: impl Into<PathBuf>, frame: u64) -> bool {
        let key = key.into();
        if let Some(entry) = self.entries.get_mut(&key) {
            entry.last_used_frame = frame;
            self.stats.hits += 1;
            self.promote(&key);
            true
        } else {
            self.stats.misses += 1;
            false
        }
    }

    pub fn insert(&mut self, key: impl Into<PathBuf>, size_bytes: u64, frame: u64, pinned: bool) {
        let key = key.into();
        if let Some(old) = self.entries.remove(&key) {
            self.stats.resident_bytes = self.stats.resident_bytes.saturating_sub(old.size_bytes);
        }
        self.entries.insert(key.clone(), CacheEntry {
            key: key.clone(),
            size_bytes,
            last_used_frame: frame,
            pinned,
        });
        self.lru.push_back(key);
        self.stats.resident_bytes += size_bytes;
        self.stats.resident_items = self.entries.len();
        self.evict_until_fit();
    }

    pub fn evict_until_fit(&mut self) {
        while self.stats.resident_bytes > self.limit_bytes {
            let Some(key) = self.lru.pop_front() else { break; };
            let remove = self.entries.get(&key).map(|e| !e.pinned).unwrap_or(false);
            if remove {
                if let Some(entry) = self.entries.remove(&key) {
                    self.stats.resident_bytes = self.stats.resident_bytes.saturating_sub(entry.size_bytes);
                    self.stats.evicted_items += 1;
                }
            } else if self.entries.contains_key(&key) {
                self.lru.push_back(key);
                break;
            }
        }
        self.stats.resident_items = self.entries.len();
    }

    fn promote(&mut self, key: &PathBuf) {
        if let Some(pos) = self.lru.iter().position(|k| k == key) {
            let value = self.lru.remove(pos).unwrap();
            self.lru.push_back(value);
        }
    }

    pub fn contains(&self, key: &PathBuf) -> bool {
        self.entries.contains_key(key)
    }
}
