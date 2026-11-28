use crate::structs::world::Vec3f;

// Camera position and the loader's camera-relative clip matrix, by columns (`clip[column][row]`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MobCamera {
    pub position: Vec3f,
    pub clip: [[f32; 4]; 4],
}
