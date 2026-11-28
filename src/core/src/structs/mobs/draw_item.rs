use super::{group::MobGroup, screen_point::ScreenPoint};

// one thing the mob markers draw; the painter makes the label text from `actor_type` and `distance`
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MobDrawItem {
    Line { a: ScreenPoint, b: ScreenPoint, group: MobGroup },
    Diamond { at: ScreenPoint, group: MobGroup },
    Label { at: ScreenPoint, actor_type: u32, distance: f32 },
    Arrow { at: ScreenPoint, dir: (f32, f32), group: MobGroup },
}
