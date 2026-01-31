use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};

#[derive(Debug)]
pub struct RefCounter(Arc<AtomicU32>);

impl RefCounter {
    pub fn new() -> Self {
        Self(Arc::new(0.into()))
    }
    pub fn refs(&self) -> u32 {
        self.0.load(Ordering::Acquire)
    }
    pub fn drop(&mut self) -> bool {
        let refs = self.0.fetch_sub(1, Ordering::Release);
        refs == 0
    }
    pub fn quiet_clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl Default for RefCounter {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for RefCounter {
    fn clone(&self) -> Self {
        self.0.fetch_add(1, Ordering::Release);
        Self(self.0.clone())
    }
}
