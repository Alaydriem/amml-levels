use levels_core::config::{LevelsConfig, MobsConfig};

#[test]
fn mob_values_out_of_range_are_clamped() {
    let low = MobsConfig {
        range: 4,
        label_range: 500,
        max_labels: 0,
        max_arrows: 99,
        hostile_color: [2.0, -1.0, f32::NAN, 1.0],
        ..MobsConfig::default()
    }
    .sanitized();
    assert_eq!((low.range, low.label_range, low.max_labels, low.max_arrows), (8, 128, 1, 32));
    assert_eq!(low.hostile_color, [1.0, 0.0, 1.0, 1.0]);
    let high = MobsConfig { range: 1000, max_labels: 99, ..MobsConfig::default() }.sanitized();
    assert_eq!((high.range, high.max_labels), (256, 32));
}

#[test]
fn levels_config_sanitizes_the_mobs_section() {
    let config = LevelsConfig { mobs: MobsConfig { range: 0, ..MobsConfig::default() }, ..LevelsConfig::default() };
    assert_eq!(config.sanitized().mobs.range, 8);
}
