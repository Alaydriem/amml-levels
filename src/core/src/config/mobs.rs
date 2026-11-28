use serde::Deserialize;

use crate::structs::mobs::{MobLabelMode, MobMode};

pub const MIN_MOB_RANGE: u32 = 8;
pub const MAX_MOB_RANGE: u32 = 256;
const DEFAULT_MOB_RANGE: u32 = 64;
const MAX_LABEL_RANGE: u32 = 128;
const DEFAULT_LABEL_RANGE: u32 = 24;
const MAX_LABELS_LIMIT: u32 = 32;
const DEFAULT_MAX_LABELS: u32 = 8;
const MAX_ARROWS_LIMIT: u32 = 32;
const DEFAULT_MAX_ARROWS: u32 = 8;

// the F3+N mob markers; colors are RGBA in 0..=1
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct MobsConfig {
    // the mode the world starts in; the key changes it for the session
    pub mode: MobMode,
    // blocks from the player, in every direction, that the scan covers
    pub range: u32,
    // mark other players with the friendly style
    pub players: bool,
    pub hostile_color: [f32; 4],
    pub friendly_color: [f32; 4],
    pub labels: MobLabelMode,
    // with near labels, mobs closer than this many blocks get a name
    pub label_range: u32,
    pub max_labels: u32,
    pub edge_arrows: bool,
    pub max_arrows: u32,
}

impl Default for MobsConfig {
    fn default() -> Self {
        Self {
            mode: MobMode::Off,
            range: DEFAULT_MOB_RANGE,
            players: false,
            hostile_color: [1.0, 0.549, 0.102, 1.0],
            friendly_color: [0.239, 0.608, 1.0, 1.0],
            labels: MobLabelMode::Aimed,
            label_range: DEFAULT_LABEL_RANGE,
            max_labels: DEFAULT_MAX_LABELS,
            edge_arrows: true,
            max_arrows: DEFAULT_MAX_ARROWS,
        }
    }
}

impl MobsConfig {
    pub fn sanitized(self) -> Self {
        Self {
            range: self.range.clamp(MIN_MOB_RANGE, MAX_MOB_RANGE),
            hostile_color: Self::color(self.hostile_color),
            friendly_color: Self::color(self.friendly_color),
            label_range: self.label_range.min(MAX_LABEL_RANGE),
            max_labels: self.max_labels.clamp(1, MAX_LABELS_LIMIT),
            max_arrows: self.max_arrows.min(MAX_ARROWS_LIMIT),
            ..self
        }
    }

    fn color(value: [f32; 4]) -> [f32; 4] {
        value.map(|c| if c.is_finite() { c.clamp(0.0, 1.0) } else { 1.0 })
    }
}
