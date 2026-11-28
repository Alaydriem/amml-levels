use amm_client::test_support::FakeTable;
use amm_core::structs::descriptor::Capability;
use amm_core::structs::event::ModEvent;
use amm_core::structs::lease::AcquireOutcome;
use amm_core::structs::registry::ModIndex;
use amml_api::testing::FakeClient;

use levels_core::structs::mobs::MobMode;

use crate::support::levels_rig::{INFO, LevelsRig, MOBS};
use crate::support::runtime_rig::RuntimeRig;

#[test]
fn a_preempting_hud_grant_holds_the_lease_and_shows_the_panel() {
    let rig = RuntimeRig::new("");
    FakeTable::set_acquire_outcome(Capability::Hud, AcquireOutcome::Preempted);

    rig.press(INFO);

    assert!(rig.info_shown());
    rig.press(INFO);
    assert_eq!(LevelsRig::released(), [Capability::Hud]);
}

#[test]
fn a_stale_hud_suspend_while_released_is_ignored() {
    let rig = RuntimeRig::new("");

    rig.push(ModEvent::Suspended { capability: Capability::Hud, by: ModIndex(2) });
    assert!(LevelsRig::released().is_empty(), "a lease the mod does not hold is not given back");
    rig.press(INFO);

    assert!(rig.info_shown());
    assert_eq!(LevelsRig::acquired(), [Capability::Hud]);
}

#[test]
fn dropping_the_session_releases_a_held_hud_lease() {
    let rig = RuntimeRig::new("");
    rig.press(INFO);
    assert!(LevelsRig::released().is_empty());

    rig.runtime.detach();

    assert_eq!(LevelsRig::released(), [Capability::Hud]);
}

// the Hud lease holds while the info panel or the mob markers want it
struct Fixture;

impl Fixture {
    fn hud(capabilities: Vec<Capability>) -> usize {
        capabilities.into_iter().filter(|capability| *capability == Capability::Hud).count()
    }

    fn acquired() -> usize {
        Self::hud(LevelsRig::acquired())
    }

    fn released() -> usize {
        Self::hud(LevelsRig::released())
    }

    fn hostile() -> &'static str {
        "mobs {
  mode = \"hostile\"
}
"
    }
}

#[test]
fn the_mobs_key_cycles_off_hostile_friendly_all_off() {
    let rig = RuntimeRig::new("");
    let mut seen = Vec::new();
    for _ in 0..4 {
        rig.press(MOBS);
        seen.push(rig.mob_mode().unwrap());
    }
    assert_eq!(seen, [MobMode::Hostile, MobMode::Friendly, MobMode::All, MobMode::Off]);
}

#[test]
fn the_mobs_key_takes_the_hud_lease() {
    let rig = RuntimeRig::new("");

    rig.press(MOBS);

    assert_eq!(LevelsRig::acquired(), [Capability::Hud]);
}

#[test]
fn the_hud_lease_goes_back_only_when_the_markers_and_the_panel_want_none() {
    let rig = RuntimeRig::new("");
    rig.press(MOBS);
    rig.press(INFO);
    rig.press(MOBS);
    rig.press(MOBS);
    rig.press(MOBS);
    assert!(LevelsRig::released().is_empty());
    assert!(rig.info_shown());

    rig.press(INFO);
    assert_eq!(LevelsRig::released(), [Capability::Hud]);

    rig.press(INFO);
    rig.press(MOBS);
    rig.press(INFO);
    assert_eq!(Fixture::released(), 1);

    rig.press(MOBS);
    rig.press(MOBS);
    rig.press(MOBS);
    assert_eq!(Fixture::released(), 2);
}

#[test]
fn a_revoked_hud_lease_is_asked_for_again_for_the_markers() {
    let rig = RuntimeRig::new("");
    rig.press(MOBS);

    rig.push(ModEvent::Revoked { capability: Capability::Hud, by: ModIndex(2) });
    assert_eq!(Fixture::acquired(), 1);

    rig.push(ModEvent::CapabilityAvailable(Capability::Hud));
    assert_eq!(Fixture::acquired(), 2);
}

#[test]
fn the_mobs_key_does_not_show_or_hide_the_info_panel() {
    let rig = RuntimeRig::new("");
    rig.press(MOBS);
    assert!(!rig.info_shown());

    rig.press(INFO);
    rig.press(MOBS);
    rig.press(MOBS);
    rig.press(MOBS);

    assert!(rig.info_shown());
}

#[test]
fn the_info_key_does_not_change_the_mob_mode() {
    let rig = RuntimeRig::new("");
    rig.press(MOBS);

    rig.press(INFO);
    rig.press(INFO);

    assert_eq!(rig.mob_mode(), Some(MobMode::Hostile));
}

#[test]
fn a_mode_setting_change_applies_at_once_and_other_changes_keep_the_session_mode() {
    let rig = RuntimeRig::new(Fixture::hostile());
    rig.press(MOBS);
    assert_eq!(rig.mob_mode(), Some(MobMode::Friendly));

    FakeTable::set_config(
        "mobs {
  mode = \"hostile\"
  range = 32
}
",
    );
    rig.push(ModEvent::SettingsChanged { paths: 1 });
    assert_eq!(rig.mob_mode(), Some(MobMode::Friendly));

    FakeTable::set_config(
        "mobs {
  mode = \"all\"
  range = 32
}
",
    );
    rig.push(ModEvent::SettingsChanged { paths: 1 });
    assert_eq!(rig.mob_mode(), Some(MobMode::All));
}

#[test]
fn leaving_the_world_sets_the_mob_mode_back_to_the_setting() {
    let rig = RuntimeRig::new(Fixture::hostile());
    rig.press(MOBS);
    assert_eq!(rig.mob_mode(), Some(MobMode::Friendly));

    rig.set_client(FakeClient::default());
    rig.tick();

    assert_eq!(rig.mob_mode(), Some(MobMode::Hostile));
    assert_eq!(Fixture::released(), 1);
}

#[test]
fn disabling_the_mod_in_the_manager_turns_the_markers_off() {
    let rig = RuntimeRig::new("");
    rig.press(MOBS);

    rig.push(ModEvent::Disabled);
    assert_eq!(rig.mob_mode(), Some(MobMode::Off));

    rig.press(MOBS);
    assert_eq!(Fixture::acquired(), 2);
}
