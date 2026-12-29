use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

// set by the stream error callback when the sound device goes away; the sound thread reads it
#[derive(Clone, Default)]
pub struct DeviceLost(Arc<AtomicBool>);

impl DeviceLost {
    pub fn mark(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn is_lost(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }

    pub fn reset(&self) {
        self.0.store(false, Ordering::SeqCst);
    }
}
