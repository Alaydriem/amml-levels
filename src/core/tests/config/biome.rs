use levels_core::config::{BiomeConfig, LevelsConfig};
use levels_core::services::{BiomeHighlighter, BiomePalette};

#[test]
fn an_unknown_target_becomes_none() {
    let mut config = LevelsConfig::default();
    config.biome.highlight = true;
    config.biome.target = "lush_cave".to_string();
    let config = config.sanitized();

    assert_eq!(config.biome.target, BiomeConfig::NO_TARGET);
    assert!(config.biome.highlight);

    let mut known = LevelsConfig::default();
    known.biome.target = "lush_caves".to_string();
    assert_eq!(known.sanitized().biome.target, "lush_caves");
}

#[test]
fn an_unknown_color_name_is_dropped() {
    let mut config = LevelsConfig::default();
    config.biome.colors.clear();
    config.biome.colors.insert("lush_caves".to_string(), [0.0, 1.0, 0.0, 1.0]);
    config.biome.colors.insert("the_moon".to_string(), [0.0, 1.0, 0.0, 1.0]);
    let config = config.sanitized();

    let names: Vec<&str> = config.biome.colors.keys().map(String::as_str).collect();
    assert_eq!(names, ["lush_caves"]);
}

#[test]
fn a_color_out_of_range_is_clamped() {
    let mut config = LevelsConfig::default();
    config.biome.colors.insert("desert".to_string(), [2.0, -1.0, f32::NAN, 1.0]);
    config.biome.line_colors.insert("deep_dark".to_string(), [2.0, -1.0, f32::NAN, 1.0]);
    let config = config.sanitized();

    let [_, _, blue, _] = BiomePalette::default_of("desert").tint;
    assert_eq!(config.biome.colors.get("desert"), Some(&[1.0, 0.0, blue, 1.0]));
    let [_, _, blue, _] = BiomePalette::default_of("deep_dark").line;
    assert_eq!(config.biome.line_colors.get("deep_dark"), Some(&[1.0, 0.0, blue, 1.0]));
}

// The settings as the manager gives them: the text of an HCL document.
fn read(text: &str) -> LevelsConfig {
    hcl::from_str::<LevelsConfig>(text).expect("the settings are read").sanitized()
}

#[test]
fn a_wrong_color_entry_is_dropped_and_the_rest_stays() {
    let config = read(
        r#"
        telemetry = true
        biome {
          highlight = true
          target = "lush_caves"
          colors {
            lush_caves = [0, 1, 0, 1]
            deep_dark = [1, 0, 0]
            desert = "red"
            plains = [1, 0, 0, 1, 1]
            the_moon = [1, 0]
            jungle = {}
          }
        }
        "#,
    );

    assert!(config.telemetry);
    assert!(config.biome.highlight);
    assert_eq!(config.biome.target, "lush_caves");
    assert_eq!(config.biome.colors.keys().collect::<Vec<_>>(), ["lush_caves"]);
    assert_eq!(config.biome.colors["lush_caves"], [0.0, 1.0, 0.0, 1.0]);
}

#[test]
fn colors_that_are_no_map_give_the_default_colors() {
    for colors in ["7", "\"red\"", "[1, 2]"] {
        let config = read(&format!("telemetry = true\nbiome {{\n  highlight = true\n  colors = {colors}\n}}\n"));

        assert!(config.telemetry && config.biome.highlight, "{colors}");
        assert_eq!(config.biome.colors, BiomeConfig::default().colors, "{colors}");
    }
}

#[test]
fn a_wrong_entry_gives_the_default_of_that_biome() {
    let config = read(
        r#"
        biome {
          highlight = true
          target = "deep_dark"
          colors {
            deep_dark = [1, 0, 0]
          }
          line_colors {
            deep_dark = "red"
            lush_caves = [0, 1, 0, 1]
          }
        }
        "#,
    );

    assert_eq!(config.biome.line_colors.keys().collect::<Vec<_>>(), ["lush_caves"]);
    let wanted = BiomeHighlighter::new(&config.biome).wanted().expect("a highlight");
    assert_eq!((wanted.color, wanted.line_color), ([224, 176, 255], [255, 225, 74]));
}

#[test]
fn line_colors_that_are_no_map_give_the_default_line_colors() {
    let config = read("biome {\n  line_colors = 7\n}\n");

    assert_eq!(config.biome.line_colors, BiomeConfig::default().line_colors);
}
