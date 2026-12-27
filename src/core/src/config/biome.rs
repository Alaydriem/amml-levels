use std::collections::BTreeMap;

use serde::Deserialize;

use super::color_table::ColorTable;
use crate::services::BiomeCatalog;
use crate::structs::biome::BiomeLines;

// the biome highlight; colors are RGBA in 0..=1
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct BiomeConfig {
    pub highlight: bool,
    // a short name from the catalog, or `NO_TARGET`
    pub target: String,
    pub lines: BiomeLines,
    // one color for each biome; sanitizing keeps catalog names only, so the catalog is the bound and nothing is evicted
    #[serde(deserialize_with = "ColorTable::read")]
    pub colors: BTreeMap<String, [f32; 4]>,
}

impl Default for BiomeConfig {
    fn default() -> Self {
        Self {
            highlight: false,
            target: Self::NO_TARGET.to_string(),
            lines: BiomeLines::default(),
            colors: BiomeCatalog::NAMES.iter().map(|name| (name.to_string(), Self::DEFAULT_COLOR)).collect(),
        }
    }
}

impl BiomeConfig {
    pub const NO_TARGET: &'static str = "none";
    // violet
    pub const DEFAULT_COLOR: [f32; 4] = [0.8, 0.56, 1.0, 1.0];

    pub fn sanitized(self) -> Self {
        let target = if BiomeCatalog::contains(&self.target) { self.target } else { Self::NO_TARGET.to_string() };
        let colors = self
            .colors
            .into_iter()
            .filter(|(name, _)| BiomeCatalog::contains(name))
            .map(|(name, color)| (name, Self::color(color)))
            .collect();
        Self { target, colors, ..self }
    }

    fn color(value: [f32; 4]) -> [f32; 4] {
        std::array::from_fn(|i| if value[i].is_finite() { value[i].clamp(0.0, 1.0) } else { Self::DEFAULT_COLOR[i] })
    }
}
