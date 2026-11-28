use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, TryLockError};

use levels_core::structs::mobs::{MobCamera, MobSnapshot};

// What the game thread hands to the frame thread: the mob snapshot, the camera and the active flag. Both sides use
// `try_lock`, so neither waits for the other.
pub struct MobShare {
    snapshot: Mutex<MobSnapshot>,
    camera: Mutex<Option<MobCamera>>,
    active: AtomicBool,
}

impl MobShare {
    pub fn new() -> Self {
        Self { snapshot: Mutex::new(MobSnapshot::default()), camera: Mutex::new(None), active: AtomicBool::new(false) }
    }

    pub fn new_shared() -> Arc<Self> {
        Arc::new(Self::new())
    }

    // Copies `from` into the shared snapshot. False when the other side holds the lock.
    pub fn publish(&self, from: &MobSnapshot) -> bool {
        match Self::try_take(&self.snapshot) {
            Some(mut guard) => {
                guard.copy_from(from);
                true
            }
            None => false,
        }
    }

    // Copies the shared snapshot into `out`. False when the other side holds the lock.
    pub fn copy_into(&self, out: &mut MobSnapshot) -> bool {
        match Self::try_take(&self.snapshot) {
            Some(guard) => {
                out.copy_from(&guard);
                true
            }
            None => false,
        }
    }

    // Skips when the lock is busy; the next tick sets it again.
    pub fn set_camera(&self, camera: Option<MobCamera>) {
        if let Some(mut guard) = Self::try_take(&self.camera) {
            *guard = camera;
        }
    }

    pub fn camera(&self) -> Option<MobCamera> {
        Self::try_take(&self.camera).and_then(|guard| *guard)
    }

    // Copies the shared camera into `out`. False when the lock is busy, and `out` keeps its value.
    pub fn copy_camera_into(&self, out: &mut Option<MobCamera>) -> bool {
        match Self::try_take(&self.camera) {
            Some(guard) => {
                *out = *guard;
                true
            }
            None => false,
        }
    }

    // Turning the markers off drops the camera, so the first frame after they come back never uses an old one.
    pub fn set_active(&self, active: bool) {
        let was_active = self.active.swap(active, Ordering::Relaxed);
        if was_active && !active {
            *self.camera.lock().unwrap_or_else(PoisonError::into_inner) = None;
        }
    }

    pub fn is_active(&self) -> bool {
        self.active.load(Ordering::Relaxed)
    }

    // Hides the markers, drops the camera and clears the active flag.
    pub fn clear(&self) {
        *self.snapshot.lock().unwrap_or_else(PoisonError::into_inner) = MobSnapshot::default();
        *self.camera.lock().unwrap_or_else(PoisonError::into_inner) = None;
        self.set_active(false);
    }

    // A copy of the shared snapshot, for tests and logs.
    pub fn snapshot(&self) -> MobSnapshot {
        self.snapshot.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    // A lock poisoned by a panic is taken as it is.
    fn try_take<T>(lock: &Mutex<T>) -> Option<MutexGuard<'_, T>> {
        match lock.try_lock() {
            Ok(guard) => Some(guard),
            Err(TryLockError::Poisoned(poisoned)) => Some(poisoned.into_inner()),
            Err(TryLockError::WouldBlock) => None,
        }
    }
}

impl Default for MobShare {
    fn default() -> Self {
        Self::new()
    }
}
