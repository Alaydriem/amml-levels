use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use amml_api::WorldRenderedExt;
use amml_api::amml_abi::WorldRendered;
use levels_core::structs::mobs::MobCamera;
use levels_core::structs::world::Vec3f;

use crate::services::LevelsLog;
use crate::types::MobShare;

// keeps the camera of each frame for the mob markers. It takes no lock of the runtime, so a frame never waits for the
// tick's scan
pub struct CameraSink {
    log: LevelsLog,
    share: Arc<MobShare>,
    warned: AtomicBool,
}

impl CameraSink {
    pub fn new(log: LevelsLog, share: Arc<MobShare>) -> Self {
        Self { log, share, warned: AtomicBool::new(false) }
    }

    // after the game's level pass: keeps the camera of this frame while the markers want it
    pub fn world_rendered(&self, event: &WorldRendered) {
        if !self.share.is_active() {
            return;
        }
        let canvas = event.canvas();
        let position = canvas.as_ref().and_then(|canvas| canvas.camera_position());
        let clip = canvas.as_ref().and_then(|canvas| canvas.clip_matrix());
        self.store(position.map(|p| Vec3f { x: p.x, y: p.y, z: p.z }), clip);
    }

    // keeps the camera of this frame. A frame without a position keeps the last camera; a frame with a position and
    // no matrix stores none, and the first of those is logged
    fn store(&self, position: Option<Vec3f>, clip: Option<[[f32; 4]; 4]>) {
        let Some(position) = position else { return };
        let camera = clip.map(|clip| MobCamera { position, clip });
        if camera.is_none() && !self.warned.swap(true, Ordering::Relaxed) {
            self.log.mobs_no_camera();
        }
        self.share.set_camera(camera);
    }
}
