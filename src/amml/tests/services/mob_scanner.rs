use amml_api::Area;
use amml_api::Screen;
use amml_api::testing::FakeClient;
use levels_core::structs::mobs::{MobMode, MobSnapshot};

use crate::support::levels_rig::{LevelsRig, MOBS};
use crate::support::runtime_rig::RuntimeRig;

struct Fixture;

impl Fixture {
    const HOSTILE: &'static str = "mobs {\n  mode = \"hostile\"\n}\n";

    fn rig(config: &str, screen: Screen) -> RuntimeRig {
        let rig = RuntimeRig::new(config);
        rig.set_client(LevelsRig::zombies_on(screen));
        rig
    }

    fn snap(rig: &RuntimeRig) -> MobSnapshot {
        rig.share.snapshot()
    }
}

#[test]
fn hostile_mode_puts_the_zombies_in_the_snapshot() {
    let rig = Fixture::rig(Fixture::HOSTILE, Screen::Hud);
    rig.tick();
    let snap = Fixture::snap(&rig);
    assert_eq!(snap.mobs.len(), 3);
    assert!(snap.visible);
    assert_eq!(snap.settings.mode, MobMode::Hostile);
}

#[test]
fn off_mode_publishes_no_markers() {
    let rig = Fixture::rig("", Screen::Hud);
    rig.tick();
    let snap = Fixture::snap(&rig);
    assert!(!snap.visible);
    assert!(snap.mobs.is_empty());
}

#[test]
fn a_pause_screen_hides_the_markers_and_a_toast_does_not() {
    for (screen, visible) in
        [(Screen::Pause, false), (Screen::Container, false), (Screen::Toast, true), (Screen::Other, true)]
    {
        let rig = Fixture::rig(Fixture::HOSTILE, screen);
        rig.tick();
        assert_eq!(Fixture::snap(&rig).visible, visible, "{screen:?}");
    }
}

#[test]
fn a_dimension_change_empties_the_snapshot() {
    let rig = Fixture::rig(Fixture::HOSTILE, Screen::Hud);
    rig.tick();
    assert_eq!(Fixture::snap(&rig).mobs.len(), 3);
    // no world to scan: only the dimension clear can empty the mob list
    rig.set_client(FakeClient { dimension: Some(1), world: None, ..LevelsRig::zombies_on(Screen::Hud) });
    rig.tick();
    assert!(Fixture::snap(&rig).mobs.is_empty());
}

#[test]
fn leaving_the_world_empties_the_snapshot() {
    let rig = Fixture::rig(Fixture::HOSTILE, Screen::Hud);
    rig.tick();
    assert_eq!(Fixture::snap(&rig).mobs.len(), 3);
    rig.set_client(FakeClient::default());
    rig.tick();
    let snap = Fixture::snap(&rig);
    assert!(snap.mobs.is_empty());
    assert!(!snap.visible);
}

#[test]
fn without_the_actor_area_the_markers_stay_empty_and_warn_once() {
    let rig = Fixture::rig(Fixture::HOSTILE, Screen::Hud);
    rig.game.withdraw_area(Area::WORLD_ACTORS_IN.at(2));
    rig.tick();
    rig.tick();
    rig.tick();
    assert!(Fixture::snap(&rig).mobs.is_empty());
    assert_eq!(rig.lines("warn levels: mob markers off, actors not served").len(), 1);
}

#[test]
fn a_mode_change_is_logged_once() {
    let rig = Fixture::rig("", Screen::Hud);
    rig.press(MOBS);
    rig.tick();
    rig.tick();
    assert_eq!(rig.lines("info levels: mob markers mode=hostile").len(), 1);
}

#[test]
fn detach_hides_the_markers() {
    let rig = Fixture::rig(Fixture::HOSTILE, Screen::Hud);
    rig.tick();
    assert!(Fixture::snap(&rig).visible);
    rig.runtime.detach();
    let snap = Fixture::snap(&rig);
    assert!(!snap.visible);
    assert!(snap.mobs.is_empty());
}

#[test]
fn a_mob_scan_adds_to_the_timed_cost_of_the_tick() {
    let rig = Fixture::rig(Fixture::HOSTILE, Screen::Hud);
    rig.tick();
    assert!(rig.runtime.inspect(|state| state.mob_us) > 0.0);
}

#[test]
fn a_tick_where_the_actor_area_goes_away_clears_the_markers() {
    let rig = Fixture::rig(Fixture::HOSTILE, Screen::Hud);
    rig.tick();
    assert_eq!(Fixture::snap(&rig).mobs.len(), 3);
    rig.game.withdraw_area(Area::WORLD_ACTORS_IN.at(2));
    rig.tick();
    assert!(Fixture::snap(&rig).mobs.is_empty());
}

#[test]
fn a_tick_without_a_block_source_clears_the_markers() {
    let rig = Fixture::rig(Fixture::HOSTILE, Screen::Hud);
    rig.tick();
    assert_eq!(Fixture::snap(&rig).mobs.len(), 3);
    rig.set_client(FakeClient { world: None, ..LevelsRig::zombies_on(Screen::Hud) });
    rig.tick();
    assert!(Fixture::snap(&rig).mobs.is_empty());
}
