use crate::structs::mobs::{MobCamera, ScreenPoint, ScreenSize};
use crate::structs::world::Vec3f;

pub struct MobProjector;

impl MobProjector {
    // Clip-space w at or below this value counts as behind the camera.
    pub const NEAR_W: f32 = 0.05;

    pub fn to_clip(camera: &MobCamera, p: Vec3f) -> [f32; 4] {
        let rel = [p.x - camera.position.x, p.y - camera.position.y, p.z - camera.position.z, 1.0];
        let mut out = [0.0_f32; 4];
        for (row, value) in out.iter_mut().enumerate() {
            *value = (0..4).map(|col| camera.clip[col][row] * rel[col]).sum();
        }
        out
    }

    pub fn project(camera: &MobCamera, screen: ScreenSize, p: Vec3f) -> Option<ScreenPoint> {
        let c = Self::to_clip(camera, p);
        if c[3] <= Self::NEAR_W {
            return None;
        }
        Some(Self::to_screen(c, screen))
    }

    // Cuts the segment where `w = NEAR_W` and keeps the part in front of the camera.
    pub fn clip_segment(
        camera: &MobCamera,
        screen: ScreenSize,
        a: Vec3f,
        b: Vec3f,
    ) -> Option<(ScreenPoint, ScreenPoint)> {
        let (mut ca, mut cb) = (Self::to_clip(camera, a), Self::to_clip(camera, b));
        let (a_in, b_in) = (ca[3] > Self::NEAR_W, cb[3] > Self::NEAR_W);
        if !a_in && !b_in {
            return None;
        }
        if a_in != b_in {
            let t = (Self::NEAR_W - ca[3]) / (cb[3] - ca[3]);
            let mut cut = [0.0_f32; 4];
            for (i, v) in cut.iter_mut().enumerate() {
                *v = ca[i] + t * (cb[i] - ca[i]);
            }
            cut[3] = Self::NEAR_W;
            if a_in {
                cb = cut;
            } else {
                ca = cut;
            }
        }
        Some((Self::to_screen(ca, screen), Self::to_screen(cb, screen)))
    }

    // Unit 2D screen direction (y down) from the screen centre towards `p`.
    // Uses the clip x and y, so it stays correct when `p` is behind the camera
    // (the same as negating the divided x and y when `w < 0`).
    pub fn direction(camera: &MobCamera, p: Vec3f) -> (f32, f32) {
        let c = Self::to_clip(camera, p);
        let (dx, dy) = (c[0], -c[1]);
        let len = (dx * dx + dy * dy).sqrt();
        if len < f32::EPSILON { (0.0, -1.0) } else { (dx / len, dy / len) }
    }

    fn to_screen(c: [f32; 4], screen: ScreenSize) -> ScreenPoint {
        let (ndc_x, ndc_y) = (c[0] / c[3], c[1] / c[3]);
        ScreenPoint { x: (ndc_x + 1.0) / 2.0 * screen.width, y: (1.0 - ndc_y) / 2.0 * screen.height }
    }
}
