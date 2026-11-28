use super::{mob::Mob, mode::MobMode, view_settings::MobViewSettings};
use crate::config::MobsConfig;

// what the draw side needs of the mob view for one frame
#[derive(Debug, Clone, PartialEq)]
pub struct MobSnapshot {
    pub mobs: Vec<Mob>,
    pub settings: MobViewSettings,
    pub hostile_color: [f32; 4],
    pub friendly_color: [f32; 4],
    pub visible: bool,
}

impl MobSnapshot {
    // Copies `other` into this snapshot. The mob list keeps its capacity, so a warm snapshot does not allocate.
    pub fn copy_from(&mut self, other: &MobSnapshot) {
        self.mobs.clear();
        self.mobs.extend_from_slice(&other.mobs);
        self.settings = other.settings;
        self.hostile_color = other.hostile_color;
        self.friendly_color = other.friendly_color;
        self.visible = other.visible;
    }
}

impl Default for MobSnapshot {
    fn default() -> Self {
        let config = MobsConfig::default();
        Self {
            mobs: Vec::new(),
            settings: MobViewSettings::from_config(&config, MobMode::Off),
            hostile_color: config.hostile_color,
            friendly_color: config.friendly_color,
            visible: false,
        }
    }
}
