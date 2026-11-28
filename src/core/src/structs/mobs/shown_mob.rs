use super::screen_point::ScreenPoint;
use crate::structs::world::Vec3f;

// a shown mob with what the layout needs from the camera; `index` points into the mob list
#[derive(Debug, Clone, Copy)]
pub(crate) struct ShownMob {
    pub index: usize,
    pub centre: Vec3f,
    pub distance: f32,
    // the centre on screen, when it is in front of the camera and inside the screen
    pub on_screen: Option<ScreenPoint>,
}
