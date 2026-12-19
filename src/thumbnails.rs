//! Bounded in-memory thumbnail cache and allow-list for the local preview protocol.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};
use std::time::UNIX_EPOCH;

use crate::converter::{render_preview_bytes, try_read_native_preview};

const MAX_CACHE_ENTRIES: usize = 600;

#[derive(Hash, PartialEq, Eq, Clone)]
struct CacheKey {
    path: String,
    size: u64,
    modified_ns: u128,
    max_dim: u32,
}

#[derive(Clone)]
struct CachedImage {
    bytes: Arc<[u8]>,
    mime: &'static str,
}

pub struct ThumbnailService {
    allowed: RwLock<HashSet<PathBuf>>,
    cache: Mutex<HashMap<CacheKey, CachedImage>>,
    order: Mutex<VecDeque<CacheKey>>,
}

impl ThumbnailService {
    pub fn new() -> Self {
        Self {
            allowed: RwLock::new(HashSet::new()),
            cache: Mutex::new(HashMap::new()),
            order: Mutex::new(VecDeque::new()),
        }
    }

    /// Replace the allow-list with paths discovered in the current workspace or dropped batch.
    pub fn set_allowed_paths(&self, paths: impl IntoIterator<Item = PathBuf>) {
        if let Ok(mut guard) = self.allowed.write() {
            guard.clear();
            for p in paths {
                guard.insert(p);
            }
        }
    }

    pub fn is_allowed(&self, path: &Path) -> bool {
        self.allowed
            .read()
            .map(|set| set.contains(path))
            .unwrap_or(false)
    }

    pub fn clear_cache(&self) {
        if let Ok(mut c) = self.cache.lock() {
            c.clear();
        }
        if let Ok(mut o) = self.order.lock() {
            o.clear();
        }
    }

    pub fn get_or_render(&self, path: &Path, max_dim: u32) -> Result<(Vec<u8>, &'static str), String> {
        if !self.is_allowed(path) {
            return Err("Path is not in active image list.".into());
        }
        let clamped_dim = max_dim.clamp(64, 1600);
        let meta = fs::metadata(path).map_err(|e| format!("{e}"))?;
        let modified_ns = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_nanos())
            .unwrap_or(0);

        if let Some(native) = try_read_native_preview(path, clamped_dim, meta.len()) {
            return Ok(native);
        }

        let key = CacheKey {
            path: path.to_string_lossy().to_lowercase(),
            size: meta.len(),
            modified_ns,
            max_dim: clamped_dim,
        };

        // Don't bloat memory cache with large modal previews.
        let use_cache = clamped_dim <= 260;
        if use_cache {
            if let Ok(cache) = self.cache.lock() {
                if let Some(hit) = cache.get(&key) {
                    return Ok((hit.bytes.to_vec(), hit.mime));
                }
            }
        }

        let (bytes, mime) = render_preview_bytes(path, clamped_dim)?;

        if use_cache {
            if let (Ok(mut cache), Ok(mut order)) = (self.cache.lock(), self.order.lock()) {
                if !cache.contains_key(&key) {
                    while order.len() >= MAX_CACHE_ENTRIES {
                        if let Some(oldest) = order.pop_front() {
                            cache.remove(&oldest);
                        }
                    }
                    order.push_back(key.clone());
                }
                cache.insert(
                    key,
                    CachedImage {
                        bytes: Arc::from(bytes.as_slice()),
                        mime,
                    },
                );
            }
        }

        Ok((bytes, mime))
    }
}
