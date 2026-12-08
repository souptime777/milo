use std::sync::atomic::AtomicU64;

#[derive(Debug, Clone, Copy)]
pub struct BatchedAtomicCounter<'a> {
    buffer: u64,
    global: &'a AtomicU64,
}

impl<'a> BatchedAtomicCounter<'a> {
    pub const FLUSH_THRESHOLD: u64 = 1024;
    pub const fn new(global: &'a AtomicU64) -> Self {
        Self { buffer: 0, global }
    }
    #[inline(always)]
    pub fn increment(&mut self) {
        self.buffer += 1;
        if self.buffer >= Self::FLUSH_THRESHOLD {
            self.flush();
        }
    }

    #[inline(always)]
    pub fn just_flushed(&self) -> bool {
        self.buffer == 0
    }

    #[inline(always)]
    pub fn flush(&mut self) {
        self.global.fetch_add(Self::FLUSH_THRESHOLD, std::sync::atomic::Ordering::Relaxed);
        self.buffer = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn batched_counter_works() {
        let nodes = AtomicU64::new(0);
        let mut node_counter = BatchedAtomicCounter::new(&nodes);

        let threshold = BatchedAtomicCounter::FLUSH_THRESHOLD;

        // 1. Before threshold, no update
        for _ in 0..threshold - 1 {
            node_counter.increment();
            assert_eq!(nodes.load(Ordering::Acquire), 0);
            assert!(!node_counter.just_flushed());
        }

        // 2. After threshold, just updated
        node_counter.increment();
        assert_eq!(nodes.load(Ordering::Acquire), BatchedAtomicCounter::FLUSH_THRESHOLD);
        assert!(node_counter.just_flushed());

        // 3. Next increment, reset flag and still same node count.
        node_counter.increment();
        assert_eq!(nodes.load(Ordering::Acquire), BatchedAtomicCounter::FLUSH_THRESHOLD);
        assert!(!node_counter.just_flushed());
    }
}