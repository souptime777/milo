use std::sync::atomic::AtomicU64;

pub struct BatchedAtomicCounter<'a> {
    buffer: u64,
    global: &'a AtomicU64,
}

impl<'a> BatchedAtomicCounter<'a> {
    const FLUSH_THRESHOLD: u64 = 1024;
    pub const fn new(global: &'a AtomicU64) -> Self {
        Self { buffer: 0, global }
    }
    #[inline]
    pub fn increment(&mut self) {
        self.buffer += 1;
        if self.buffer >= Self::FLUSH_THRESHOLD {
            self.flush();
        }
    }

    #[inline]
    pub fn just_flushed(&self) -> bool {
        self.buffer == 0
    }

    #[inline]
    pub fn flush(&mut self) {
        self.global.fetch_add(Self::FLUSH_THRESHOLD, std::sync::atomic::Ordering::Relaxed);
        self.buffer = 0;
    }
}