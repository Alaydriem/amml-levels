use super::{bounds::MobBounds, group::MobGroup};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mob {
    pub bounds: MobBounds,
    pub actor_type: u32,
    pub group: MobGroup,
}
