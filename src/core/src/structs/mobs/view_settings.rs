use super::{label_mode::MobLabelMode, mode::MobMode};
use crate::config::MobsConfig;

// what the marker layout needs from the config and from the key
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MobViewSettings {
    pub mode: MobMode,
    pub labels: MobLabelMode,
    pub label_range: f32,
    pub max_labels: usize,
    pub edge_arrows: bool,
    pub max_arrows: usize,
}

impl MobViewSettings {
    pub fn from_config(config: &MobsConfig, mode: MobMode) -> Self {
        Self {
            mode,
            labels: config.labels,
            label_range: config.label_range as f32,
            max_labels: config.max_labels as usize,
            edge_arrows: config.edge_arrows,
            max_arrows: config.max_arrows as usize,
        }
    }
}
