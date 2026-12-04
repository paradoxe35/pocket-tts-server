//! The responses of recent requests, so that the same text asked again with the same voice and
//! format is answered from memory. Least recently used entries go first once `max_bytes` is
//! reached.

use bytes::Bytes;
use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex};

pub type Chunks = Arc<Vec<Bytes>>;

pub struct AudioCache {
    max_bytes: usize,
    inner: Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    entries: HashMap<u64, (Chunks, usize)>,
    order: VecDeque<u64>,
    bytes: usize,
}

pub fn key(parts: &[&dyn std::fmt::Debug]) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for part in parts {
        format!("{part:?}").hash(&mut hasher);
    }
    hasher.finish()
}

impl AudioCache {
    pub fn new(max_bytes: usize) -> Self {
        Self {
            max_bytes,
            inner: Mutex::default(),
        }
    }

    pub fn enabled(&self) -> bool {
        self.max_bytes > 0
    }

    pub fn get(&self, key: u64) -> Option<Chunks> {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let chunks = inner.entries.get(&key)?.0.clone();
        inner.order.retain(|k| *k != key);
        inner.order.push_back(key);
        Some(chunks)
    }

    pub fn put(&self, key: u64, chunks: Vec<Bytes>) {
        let size: usize = chunks.iter().map(Bytes::len).sum();
        if size == 0 || size > self.max_bytes / 4 {
            return;
        }
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, old)) = inner.entries.remove(&key) {
            inner.bytes -= old;
            inner.order.retain(|k| *k != key);
        }
        while inner.bytes + size > self.max_bytes {
            let Some(oldest) = inner.order.pop_front() else {
                break;
            };
            if let Some((_, old)) = inner.entries.remove(&oldest) {
                inner.bytes -= old;
            }
        }
        inner.entries.insert(key, (Arc::new(chunks), size));
        inner.order.push_back(key);
        inner.bytes += size;
    }

    pub fn clear(&self) {
        *self.inner.lock().unwrap_or_else(|e| e.into_inner()) = Inner::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_most_recent_within_the_budget() {
        let cache = AudioCache::new(1000);
        for key in 1..=4 {
            cache.put(
                key,
                vec![Bytes::from(vec![0; 200]), Bytes::from(vec![0; 40])],
            );
        }
        assert!(cache.get(1).is_some());
        cache.put(5, vec![Bytes::from(vec![0; 240])]);
        assert!(cache.get(2).is_none(), "the least recently used goes first");
        for key in [1, 3, 4, 5] {
            assert!(cache.get(key).is_some(), "{key}");
        }
        cache.put(6, vec![Bytes::from(vec![0; 251])]);
        assert!(
            cache.get(6).is_none(),
            "entries over a quarter of the budget are not kept"
        );
        cache.clear();
        assert!(cache.get(1).is_none());
    }

    #[test]
    fn keys_tell_requests_apart() {
        assert_eq!(
            key(&[&"english", &"alba", &"Hi"]),
            key(&[&"english", &"alba", &"Hi"])
        );
        assert_ne!(
            key(&[&"english", &"alba", &"Hi"]),
            key(&[&"english", &"anna", &"Hi"])
        );
        assert_ne!(key(&[&"ab", &"c"]), key(&[&"a", &"bc"]));
    }
}
