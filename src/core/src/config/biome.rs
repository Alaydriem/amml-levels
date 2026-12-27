use std::collections::BTreeMap;

use serde::Deserialize;

use super::color_table::ColorTable;
use crate::services::{BiomeCatalog, BiomePalette};
use crate::structs::biome::BiomeLines;

// the biome highlight; colors are RGBA in 0..=1
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct BiomeConfig {
    pub highlight: bool,
    // a short name from the catalog, or `NO_TARGET`
    pub target: String,
    pub lines: BiomeLines,
    // one tint and one line color for each biome; sanitizing keeps catalog names only, so the catalog is the bound and
    // nothing is evicted
    #[serde(deserialize_with = "ColorTable::read_tints")]
    pub colors: BTreeMap<String, [f32; 4]>,
    #[serde(deserialize_with = "ColorTable::read_lines")]
    pub line_colors: BTreeMap<String, [f32; 4]>,
}

impl Default for BiomeConfig {
    fn default() -> Self {
        Self {
            highlight: false,
            target: Self::NO_TARGET.to_string(),
            lines: BiomeLines::default(),
            colors: BiomePalette::tints(),
            line_colors: BiomePalette::lines(),
        }
    }
}

impl BiomeConfig {
    pub const NO_TARGET: &'static str = "none";

    pub fn sanitized(self) -> Self {
        let target = if BiomeCatalog::contains(&self.target) { self.target } else { Self::NO_TARGET.to_string() };
        let colors = Self::known(self.colors, |name| BiomePalette::default_of(name).tint);
        let line_colors = Self::known(self.line_colors, |name| BiomePalette::default_of(name).line);
        Self { target, colors, line_colors, ..self }
    }

    // the entries of catalog names, each channel in 0..=1; a channel that is no number takes the biome's default
    fn known(colors: BTreeMap<String, [f32; 4]>, default_of: fn(&str) -> [f32; 4]) -> BTreeMap<String, [f32; 4]> {
        colors
            .into_iter()
            .filter(|(name, _)| BiomeCatalog::contains(name))
            .map(|(name, color)| {
                let color = Self::color(color, default_of(&name));
                (name, color)
            })
            .collect()
    }

    fn color(value: [f32; 4], default: [f32; 4]) -> [f32; 4] {
        std::array::from_fn(|i| if value[i].is_finite() { value[i].clamp(0.0, 1.0) } else { default[i] })
    }
}
