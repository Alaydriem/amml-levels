use levels_core::config::BiomeConfig;
use levels_core::services::BiomeHighlighter;
use levels_core::structs::biome::{BiomeHighlight, BiomeKeyAction, BiomeLines};
use levels_core::structs::manager::ManagerSignal;

struct Fixture;

impl Fixture {
    fn config(target: &str) -> BiomeConfig {
        BiomeConfig { highlight: true, target: target.to_string(), ..BiomeConfig::default() }
    }

    fn colored(target: &str, color: [f32; 4]) -> BiomeConfig {
        let mut config = Self::config(target);
        config.colors.insert(target.to_string(), color);
        config
    }

    fn lined(target: &str, color: [f32; 4]) -> BiomeConfig {
        let mut config = Self::config(target);
        config.line_colors.insert(target.to_string(), color);
        config
    }

    fn violet(name: &'static str) -> BiomeHighlight {
        BiomeHighlight { name, color: [204, 143, 255], line_color: [255, 255, 255], lines: BiomeLines::Flat }
    }

    fn deep_dark() -> BiomeHighlight {
        BiomeHighlight { color: [224, 176, 255], line_color: [255, 225, 74], ..Self::violet("deep_dark") }
    }
}

#[test]
fn the_first_setting_counts_at_once() {
    let highlighter = BiomeHighlighter::new(&Fixture::config("lush_caves"));

    assert_eq!(highlighter.wanted(), Some(Fixture::violet("lush_caves")));
}

#[test]
fn a_dragged_color_gives_one_change() {
    let mut highlighter = BiomeHighlighter::new(&Fixture::config("lush_caves"));
    let mut seen = vec![highlighter.wanted()];

    for step in 0..10 {
        let color = [step as f32 / 10.0, 0.0, 0.0, 1.0];
        highlighter.apply_config(&Fixture::colored("lush_caves", color));
        highlighter.frame(1.0 + f64::from(step) * 0.25);
        seen.push(highlighter.wanted());
    }
    // the last change was stamped at 3.25
    highlighter.frame(3.5);
    seen.push(highlighter.wanted());
    highlighter.frame(3.75);
    seen.push(highlighter.wanted());
    seen.dedup();

    let dragged = BiomeHighlight { color: [230, 0, 0], ..Fixture::violet("lush_caves") };
    assert_eq!(seen, [Some(Fixture::violet("lush_caves")), Some(dragged)]);
}

#[test]
fn a_change_of_each_biome_setting_waits() {
    let start = Fixture::config("lush_caves");
    let changes = [
        Fixture::config("deep_dark"),
        BiomeConfig { lines: BiomeLines::Grid, ..start.clone() },
        Fixture::colored("lush_caves", [1.0, 0.0, 0.0, 1.0]),
        Fixture::lined("lush_caves", [1.0, 0.0, 0.0, 1.0]),
    ];
    for change in changes {
        let mut highlighter = BiomeHighlighter::new(&start);
        highlighter.apply_config(&change);
        highlighter.frame(10.0);
        highlighter.frame(10.25);
        assert_eq!(highlighter.wanted(), Some(Fixture::violet("lush_caves")), "{change:?}");

        highlighter.frame(10.5);
        assert_ne!(highlighter.wanted(), Some(Fixture::violet("lush_caves")), "{change:?}");
    }
}

#[test]
fn none_as_target_clears() {
    let mut highlighter = BiomeHighlighter::new(&Fixture::config("lush_caves"));

    highlighter.apply_config(&Fixture::config(BiomeConfig::NO_TARGET));
    highlighter.frame(1.0);
    highlighter.frame(1.5);

    assert_eq!(highlighter.wanted(), None);
}

#[test]
fn turning_the_highlight_off_takes_effect_at_once() {
    let mut highlighter = BiomeHighlighter::new(&Fixture::config("lush_caves"));

    highlighter.apply_config(&BiomeConfig { highlight: false, ..Fixture::config("lush_caves") });
    assert_eq!(highlighter.wanted(), None);

    highlighter.apply_config(&Fixture::config("lush_caves"));
    highlighter.frame(1.0);
    assert_eq!(highlighter.wanted(), None);
    highlighter.frame(1.5);
    assert_eq!(highlighter.wanted(), Some(Fixture::violet("lush_caves")));
}

#[test]
fn disable_clears_and_enable_brings_it_back() {
    let mut highlighter = BiomeHighlighter::new(&Fixture::config("lush_caves"));

    highlighter.signal(ManagerSignal::Disabled);
    assert_eq!(highlighter.wanted(), None);

    highlighter.signal(ManagerSignal::Enabled);
    assert_eq!(highlighter.wanted(), Some(Fixture::violet("lush_caves")));
}

#[test]
fn a_change_of_another_setting_does_not_start_the_wait_again() {
    let mut highlighter = BiomeHighlighter::new(&Fixture::config("lush_caves"));
    let change = Fixture::config("deep_dark");

    highlighter.apply_config(&change);
    highlighter.frame(10.0);
    // the same settings again, and the color of a biome that is not the target
    highlighter.apply_config(&change);
    let mut other = change.clone();
    other.colors.insert("desert".to_string(), [1.0, 0.0, 0.0, 1.0]);
    highlighter.apply_config(&other);
    highlighter.frame(10.25);
    assert_eq!(highlighter.wanted(), Some(Fixture::violet("lush_caves")));
    highlighter.frame(10.5);

    assert_eq!(highlighter.wanted(), Some(Fixture::deep_dark()));
}

#[test]
fn a_change_back_to_the_first_value_drops_the_wait() {
    let start = Fixture::config("lush_caves");
    let mut highlighter = BiomeHighlighter::new(&start);

    highlighter.apply_config(&Fixture::config("deep_dark"));
    highlighter.frame(10.0);
    highlighter.apply_config(&start);
    highlighter.frame(10.5);
    assert_eq!(highlighter.wanted(), Some(Fixture::violet("lush_caves")));

    // the same change once more waits from its own first frame
    highlighter.apply_config(&Fixture::config("deep_dark"));
    highlighter.frame(20.0);
    highlighter.frame(20.25);
    assert_eq!(highlighter.wanted(), Some(Fixture::violet("lush_caves")));
    highlighter.frame(20.5);
    assert_eq!(highlighter.wanted(), Some(Fixture::deep_dark()));
}

#[test]
fn the_biome_key_asks_for_the_opposite_of_the_saved_switch() {
    let on = BiomeHighlighter::new(&Fixture::config("lush_caves"));
    let off = BiomeHighlighter::new(&BiomeConfig { highlight: false, ..Fixture::config("lush_caves") });

    assert_eq!(on.key(), Some(BiomeKeyAction::Turn(false)));
    assert_eq!(off.key(), Some(BiomeKeyAction::Turn(true)));
}

#[test]
fn the_biome_key_is_refused_with_no_known_target() {
    for target in [BiomeConfig::NO_TARGET, "not_a_biome"] {
        for highlight in [false, true] {
            let highlighter = BiomeHighlighter::new(&BiomeConfig { highlight, ..Fixture::config(target) });

            assert_eq!(highlighter.key(), Some(BiomeKeyAction::Refuse), "{target} {highlight}");
        }
    }
}

#[test]
fn the_biome_key_does_nothing_while_the_mod_is_disabled() {
    let mut highlighter = BiomeHighlighter::new(&Fixture::config("lush_caves"));

    highlighter.signal(ManagerSignal::Disabled);

    assert_eq!(highlighter.key(), None);
}

#[test]
fn a_saved_biome_key_press_counts_at_once() {
    let mut highlighter = BiomeHighlighter::new(&BiomeConfig { highlight: false, ..Fixture::config("lush_caves") });

    highlighter.saved(true);
    assert_eq!(highlighter.wanted(), Some(Fixture::violet("lush_caves")));
    assert_eq!(highlighter.key(), Some(BiomeKeyAction::Turn(false)));

    highlighter.saved(false);
    assert_eq!(highlighter.wanted(), None);
    assert_eq!(highlighter.key(), Some(BiomeKeyAction::Turn(true)));
}

#[test]
fn a_saved_biome_key_press_takes_the_target_that_still_waits() {
    let mut highlighter = BiomeHighlighter::new(&BiomeConfig { highlight: false, ..Fixture::config("lush_caves") });
    highlighter.apply_config(&BiomeConfig { highlight: false, ..Fixture::config("deep_dark") });

    highlighter.saved(true);

    assert_eq!(highlighter.wanted(), Some(Fixture::deep_dark()));
}

#[test]
fn a_changed_line_color_counts_after_the_wait() {
    let mut highlighter = BiomeHighlighter::new(&Fixture::config("lush_caves"));

    highlighter.apply_config(&Fixture::lined("lush_caves", [1.0, 0.0, 0.0, 1.0]));
    highlighter.frame(10.0);
    highlighter.frame(10.5);

    let red = BiomeHighlight { line_color: [255, 0, 0], ..Fixture::violet("lush_caves") };
    assert_eq!(highlighter.wanted(), Some(red));
}

#[test]
fn a_biome_with_no_entry_gets_its_own_default_pair() {
    let mut config = Fixture::config("deep_dark");
    config.colors.clear();
    config.line_colors.clear();

    assert_eq!(BiomeHighlighter::new(&config).wanted(), Some(Fixture::deep_dark()));
}
