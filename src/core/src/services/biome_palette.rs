use std::collections::BTreeMap;

use crate::services::BiomeCatalog;
use crate::structs::biome::BiomeColors;

// the colors each biome starts with, picked to show well on its blocks
pub struct BiomePalette;

impl BiomePalette {
    // jungles, forests, plains, swamps, taigas, savannas and hills
    const GREEN: BiomeColors = BiomeColors { tint: [1.0, 0.31, 0.639, 1.0], line: [1.0, 1.0, 1.0, 1.0] };
    // sand
    const SAND: BiomeColors = BiomeColors { tint: [1.0, 0.31, 0.639, 1.0], line: [0.063, 0.094, 0.251, 1.0] };
    // cherry blossom, whose leaves are pink
    const CHERRY: BiomeColors = BiomeColors { tint: [0.31, 0.549, 1.0, 1.0], line: [1.0, 1.0, 1.0, 1.0] };
    // badlands and mushroom islands
    const BADLANDS: BiomeColors = BiomeColors { tint: [0.251, 0.878, 1.0, 1.0], line: [1.0, 1.0, 1.0, 1.0] };
    // snowy land with dark leaves, dirt sides and snow layers
    const SNOW_DARK_BLOCKS: BiomeColors = BiomeColors { tint: [1.0, 0.361, 0.878, 1.0], line: [1.0, 1.0, 1.0, 1.0] };
    // snow and ice
    const SNOW: BiomeColors = BiomeColors { tint: [1.0, 0.361, 0.878, 1.0], line: [0.063, 0.094, 0.251, 1.0] };
    // oceans and rivers
    const WATER: BiomeColors = BiomeColors { tint: [1.0, 0.31, 0.639, 1.0], line: [1.0, 1.0, 1.0, 1.0] };
    // lush caves
    const LUSH: BiomeColors = BiomeColors { tint: [0.8, 0.561, 1.0, 1.0], line: [1.0, 1.0, 1.0, 1.0] };
    // bare stone
    const STONE: BiomeColors = BiomeColors { tint: [0.8, 0.561, 1.0, 1.0], line: [1.0, 0.882, 0.29, 1.0] };
    // dark blocks
    const DARK: BiomeColors = BiomeColors { tint: [0.878, 0.69, 1.0, 1.0], line: [1.0, 0.882, 0.29, 1.0] };
    // the red and dark blocks of the Nether
    const NETHER: BiomeColors = BiomeColors { tint: [0.251, 0.878, 1.0, 1.0], line: [1.0, 0.882, 0.29, 1.0] };
    // warped blocks
    const WARPED: BiomeColors = BiomeColors { tint: [1.0, 0.31, 0.639, 1.0], line: [1.0, 0.882, 0.29, 1.0] };

    // every biome of the catalog is in exactly one group
    pub const GROUPS: [(BiomeColors, &'static [&'static str]); 12] = [
        (
            Self::GREEN,
            &[
                "bamboo_jungle",
                "bamboo_jungle_hills",
                "jungle",
                "jungle_edge",
                "jungle_edge_mutated",
                "jungle_hills",
                "jungle_mutated",
                "forest",
                "forest_hills",
                "flower_forest",
                "dappled_forest",
                "birch_forest",
                "birch_forest_hills",
                "birch_forest_hills_mutated",
                "birch_forest_mutated",
                "roofed_forest",
                "roofed_forest_mutated",
                "plains",
                "sunflower_plains",
                "swampland",
                "swampland_mutated",
                "mangrove_swamp",
                "taiga",
                "taiga_hills",
                "taiga_mutated",
                "mega_taiga",
                "mega_taiga_hills",
                "redwood_taiga_hills_mutated",
                "redwood_taiga_mutated",
                "savanna",
                "savanna_mutated",
                "savanna_plateau",
                "savanna_plateau_mutated",
                "meadow",
                "extreme_hills",
                "extreme_hills_edge",
                "extreme_hills_mutated",
                "extreme_hills_plus_trees",
                "extreme_hills_plus_trees_mutated",
                "pale_garden",
            ],
        ),
        (Self::SAND, &["desert", "desert_hills", "desert_mutated", "beach", "stone_beach"]),
        (Self::CHERRY, &["cherry_grove"]),
        (
            Self::BADLANDS,
            &[
                "mesa",
                "mesa_bryce",
                "mesa_plateau",
                "mesa_plateau_mutated",
                "mesa_plateau_stone",
                "mesa_plateau_stone_mutated",
                "mushroom_island",
                "mushroom_island_shore",
            ],
        ),
        (Self::SNOW, &["cold_beach", "frozen_peaks", "ice_caves", "ice_plains_spikes", "jagged_peaks", "snowy_slopes"]),
        (
            Self::SNOW_DARK_BLOCKS,
            &[
                "cold_taiga",
                "cold_taiga_hills",
                "cold_taiga_mutated",
                "grove",
                "ice_plains",
                "ice_mountains",
                "frozen_river",
            ],
        ),
        (
            Self::WATER,
            &[
                "ocean",
                "cold_ocean",
                "deep_cold_ocean",
                "deep_frozen_ocean",
                "deep_lukewarm_ocean",
                "deep_ocean",
                "deep_warm_ocean",
                "frozen_ocean",
                "legacy_frozen_ocean",
                "lukewarm_ocean",
                "warm_ocean",
                "river",
            ],
        ),
        (Self::LUSH, &["lush_caves"]),
        (Self::STONE, &["dripstone_caves", "stony_peaks", "sulfur_caves"]),
        (Self::DARK, &["deep_dark"]),
        (Self::NETHER, &["basalt_deltas", "crimson_forest", "hell", "soulsand_valley"]),
        (Self::WARPED, &["warped_forest"]),
    ];

    // a name that no group holds gets the colors of the first group
    pub fn default_of(name: &str) -> BiomeColors {
        Self::GROUPS.iter().find(|(_, names)| names.contains(&name)).map_or(Self::GREEN, |(colors, _)| *colors)
    }

    pub(crate) fn tints() -> BTreeMap<String, [f32; 4]> {
        Self::table(|colors| colors.tint)
    }

    pub(crate) fn lines() -> BTreeMap<String, [f32; 4]> {
        Self::table(|colors| colors.line)
    }

    fn table(pick: fn(BiomeColors) -> [f32; 4]) -> BTreeMap<String, [f32; 4]> {
        BiomeCatalog::NAMES.iter().map(|name| (name.to_string(), pick(Self::default_of(name)))).collect()
    }
}
