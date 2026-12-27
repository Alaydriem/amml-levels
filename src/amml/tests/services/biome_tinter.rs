use alaydriem_levels::services::{BiomeTinter, LevelsLog};
use amm_client::test_support::FakeTable;
use amm_core::structs::event::ModEvent;
use amml_api::testing::FakeGame;
use amml_api::{Area, TintLines};
use levels_core::structs::biome::{BiomeHighlight, BiomeLines};

use crate::support::levels_rig::{LevelsRig, TOGGLE};
use crate::support::runtime_rig::RuntimeRig;

const LUSH: &str = "biome {\n  highlight = true\n  target = \"lush_caves\"\n}\n";
const VIOLET: [u8; 3] = [204, 143, 255];

struct Fixture;

impl Fixture {
    fn serving() -> FakeGame {
        let game = FakeGame::new();
        game.offer_area(Area::RENDER_BIOME_TINT);
        game
    }

    fn tinter(game: &FakeGame) -> BiomeTinter {
        let ctx = game.ctx();
        BiomeTinter::new(ctx, LevelsLog::new(ctx.log()))
    }

    fn lush() -> Option<BiomeHighlight> {
        Some(BiomeHighlight { name: "lush_caves", color: VIOLET, lines: BiomeLines::Grid })
    }

    fn lines(game: &FakeGame) -> Vec<String> {
        game.logs().into_iter().filter(|line| line.contains("levels: biome highlight")).collect()
    }

    fn held(lines: TintLines) -> Option<(String, [u8; 3], TintLines)> {
        Some(("minecraft:lush_caves".to_string(), VIOLET, lines))
    }
}

#[test]
fn the_loader_is_called_only_for_a_change() {
    let game = Fixture::serving();
    game.open_gate();
    let mut tinter = Fixture::tinter(&game);

    tinter.tick(None);
    tinter.tick(Fixture::lush());
    tinter.tick(Fixture::lush());
    assert_eq!(game.biome_tint(), Fixture::held(TintLines::Grid));
    tinter.tick(None);
    tinter.tick(None);

    assert_eq!(game.biome_tint(), None);
    assert_eq!(game.biome_tint_calls(), 2);
    let lines = Fixture::lines(&game);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].contains("minecraft:lush_caves") && lines[0].contains("grid"), "{lines:?}");
    assert_eq!(lines[1], "info levels: biome highlight off");
}

#[test]
fn not_ready_is_tried_again() {
    let game = Fixture::serving();
    let mut tinter = Fixture::tinter(&game);

    tinter.tick(Fixture::lush());
    assert_eq!(game.biome_tint(), None);
    game.open_gate();
    tinter.tick(Fixture::lush());

    assert_eq!(game.biome_tint(), Fixture::held(TintLines::Grid));
}

#[test]
fn a_refused_tint_is_logged_once_and_tried_at_the_next_change() {
    let game = Fixture::serving();
    game.open_gate();
    game.refuse_biome_tint(true);
    let mut tinter = Fixture::tinter(&game);

    tinter.tick(Fixture::lush());
    game.refuse_biome_tint(false);
    tinter.tick(Fixture::lush());
    assert_eq!(game.biome_tint_calls(), 0);
    assert_eq!(Fixture::lines(&game).len(), 1);

    tinter.tick(Fixture::lush().map(|lush| BiomeHighlight { lines: BiomeLines::Flat, ..lush }));
    assert_eq!(game.biome_tint(), Fixture::held(TintLines::Flat));
}

#[test]
fn the_highlight_needs_no_overlay_and_no_lease() {
    let rig = RuntimeRig::new(LUSH);

    assert_eq!(rig.game.biome_tint(), Fixture::held(TintLines::Flat));
    assert!(LevelsRig::acquired().is_empty());
}

#[test]
fn a_biome_setting_turned_off_in_the_manager_clears_the_tint() {
    let rig = RuntimeRig::new(LUSH);

    FakeTable::set_config("biome {\n  highlight = false\n  target = \"lush_caves\"\n}\n");
    rig.push(ModEvent::SettingsChanged { paths: 1 });

    assert_eq!(rig.game.biome_tint(), None);
}

#[test]
fn a_mod_disabled_in_the_manager_clears_the_biome_tint_until_it_is_enabled() {
    let rig = RuntimeRig::new(LUSH);

    rig.push(ModEvent::Disabled);
    assert_eq!(rig.game.biome_tint(), None);

    rig.push(ModEvent::Enabled);
    assert_eq!(rig.game.biome_tint(), Fixture::held(TintLines::Flat));
}

#[test]
fn without_the_area_nothing_is_called_and_the_labels_still_work() {
    let rig = LevelsRig::without(Area::RENDER_BIOME_TINT, LUSH);
    rig.set_client(LevelsRig::in_world());

    rig.tick();
    rig.press(TOGGLE);
    rig.tick();
    rig.frame();

    assert_eq!(rig.game.biome_tint_calls(), 0);
    assert_eq!(rig.lines("warn levels: biome highlight"), ["warn levels: biome highlight not available"]);
    assert!(rig.lines("info levels: biome highlight").is_empty());
    assert_eq!(rig.lines("info levels: mesh built slot=label").len(), 1);
}
