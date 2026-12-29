use levels_core::config::BiomeConfig;
use levels_core::services::{BiomeCatalog, BiomePalette};

struct Fixture;

impl Fixture {
    fn bytes(color: [f32; 4]) -> u32 {
        color[..3].iter().fold(0, |all, channel| (all << 8) | (channel * 255.0).round() as u32)
    }
}

#[test]
fn each_biome_of_the_catalog_is_in_exactly_one_group() {
    for name in BiomeCatalog::NAMES {
        let groups = BiomePalette::GROUPS.iter().filter(|(_, names)| names.contains(&name)).count();
        assert_eq!(groups, 1, "{name}");
    }
    let listed: usize = BiomePalette::GROUPS.iter().map(|(_, names)| names.len()).sum();
    assert_eq!(listed, BiomeCatalog::NAMES.len());
}

#[test]
fn each_kind_of_biome_has_its_own_tint_and_line() {
    let expected = [
        ("jungle", 0xFF4FA3, 0xFFFFFF),
        ("pale_garden", 0xFF4FA3, 0xFFFFFF),
        ("desert", 0xFF4FA3, 0x101840),
        ("beach", 0xFF4FA3, 0x101840),
        ("stone_beach", 0xFF4FA3, 0x101840),
        ("cherry_grove", 0x4F8CFF, 0xFFFFFF),
        ("mesa", 0x40E0FF, 0xFFFFFF),
        ("mushroom_island", 0x40E0FF, 0xFFFFFF),
        ("cold_beach", 0xFF5CE0, 0x101840),
        ("cold_taiga", 0xFF5CE0, 0xFFFFFF),
        ("cold_taiga_hills", 0xFF5CE0, 0xFFFFFF),
        ("cold_taiga_mutated", 0xFF5CE0, 0xFFFFFF),
        ("grove", 0xFF5CE0, 0xFFFFFF),
        ("ice_plains", 0xFF5CE0, 0xFFFFFF),
        ("ice_mountains", 0xFF5CE0, 0xFFFFFF),
        ("frozen_river", 0xFF5CE0, 0xFFFFFF),
        ("frozen_peaks", 0xFF5CE0, 0x101840),
        ("ice_caves", 0xFF5CE0, 0x101840),
        ("ice_plains_spikes", 0xFF5CE0, 0x101840),
        ("jagged_peaks", 0xFF5CE0, 0x101840),
        ("snowy_slopes", 0xFF5CE0, 0x101840),
        ("frozen_ocean", 0xFF4FA3, 0xFFFFFF),
        ("river", 0xFF4FA3, 0xFFFFFF),
        ("lush_caves", 0xCC8FFF, 0xFFFFFF),
        ("sulfur_caves", 0xCC8FFF, 0xFFE14A),
        ("deep_dark", 0xE0B0FF, 0xFFE14A),
        ("hell", 0x40E0FF, 0xFFE14A),
        ("crimson_forest", 0x40E0FF, 0xFFE14A),
        ("basalt_deltas", 0x40E0FF, 0xFFE14A),
        ("soulsand_valley", 0x40E0FF, 0xFFE14A),
        ("warped_forest", 0xFF4FA3, 0xFFE14A),
    ];
    for (name, tint, line) in expected {
        let colors = BiomePalette::default_of(name);
        assert_eq!((Fixture::bytes(colors.tint), Fixture::bytes(colors.line)), (tint, line), "{name}");
    }
}

#[test]
fn the_default_settings_hold_the_pair_of_each_biome() {
    let config = BiomeConfig::default();

    assert_eq!(config.colors.len(), BiomeCatalog::NAMES.len());
    assert_eq!(config.line_colors.len(), BiomeCatalog::NAMES.len());
    for name in BiomeCatalog::NAMES {
        let colors = BiomePalette::default_of(name);
        assert_eq!((config.colors[name], config.line_colors[name]), (colors.tint, colors.line), "{name}");
    }
}
