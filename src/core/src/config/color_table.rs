use std::collections::BTreeMap;

use serde::de::IgnoredAny;
use serde::{Deserialize, Deserializer};

use super::color_entry::ColorEntry;
use crate::services::BiomePalette;

// `biome.colors` or `biome.line_colors` as the settings file has it. A wrong entry is
// dropped, so it does not fail the other settings
#[derive(Deserialize)]
#[serde(untagged)]
pub(crate) enum ColorTable {
    Entries(BTreeMap<String, ColorEntry>),
    Wrong(IgnoredAny),
}

impl ColorTable {
    pub(crate) fn read_tints<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<BTreeMap<String, [f32; 4]>, D::Error> {
        Self::read(deserializer, BiomePalette::tints)
    }

    pub(crate) fn read_lines<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<BTreeMap<String, [f32; 4]>, D::Error> {
        Self::read(deserializer, BiomePalette::lines)
    }

    // a value that is no map gives the default colors
    fn read<'de, D: Deserializer<'de>>(
        deserializer: D,
        defaults: fn() -> BTreeMap<String, [f32; 4]>,
    ) -> Result<BTreeMap<String, [f32; 4]>, D::Error> {
        Ok(match Self::deserialize(deserializer)? {
            Self::Entries(entries) => entries
                .into_iter()
                .filter_map(|(name, entry)| match entry {
                    ColorEntry::Color(color) => Some((name, color)),
                    ColorEntry::Wrong(_) => None,
                })
                .collect(),
            Self::Wrong(_) => defaults(),
        })
    }
}
