use levels_core::config::MobsConfig;
use levels_core::services::MobView;
use levels_core::structs::frame::FrameStatus;
use levels_core::structs::info::ActorSample;
use levels_core::structs::manager::ManagerSignal;
use levels_core::structs::mobs::{MobBounds, MobMode, MobSnapshot, TopScreen};
use levels_core::structs::world::Vec3f;

use crate::support::frames::Frames;

const ZOMBIE: u32 = 0x30B20;

struct Fixture;

impl Fixture {
    fn hostile() -> MobsConfig {
        MobsConfig { mode: MobMode::Hostile, ..MobsConfig::default() }
    }

    // a view that has joined a world with the hostile setting
    fn joined() -> MobView {
        let mut view = MobView::new(&Fixture::hostile());
        view.frame(&Frames::in_world(0));
        view
    }

    fn zombies(view: &mut MobView) {
        let mut query = |_area: MobBounds, out: &mut [ActorSample]| -> usize {
            for (i, slot) in out.iter_mut().take(3).enumerate() {
                let at = Vec3f { x: 10.0 + i as f32 * 2.0, y: 64.0, z: -20.0 };
                let bounds = MobBounds::cube(at, 0.3);
                *slot = ActorSample { min: bounds.min, max: bounds.max, actor_type: ZOMBIE, is_local_player: false };
            }
            3
        };
        view.scan(Vec3f { x: 10.0, y: 64.0, z: -20.0 }, &mut query);
    }

    // a scan whose top query comes back full, so the planner splits; later queries find one zombie each
    fn split_scan(view: &mut MobView) {
        let mut calls = 0;
        let mut query = |_area: MobBounds, out: &mut [ActorSample]| -> usize {
            calls += 1;
            let at = Vec3f { x: calls as f32, y: 64.0, z: -20.0 };
            let bounds = MobBounds::cube(at, 0.3);
            let zombie = ActorSample { min: bounds.min, max: bounds.max, actor_type: ZOMBIE, is_local_player: false };
            if calls == 1 {
                out.fill(zombie);
                out.len()
            } else {
                out[0] = zombie;
                1
            }
        };
        view.scan(Vec3f { x: 10.0, y: 64.0, z: -20.0 }, &mut query);
    }

    // the ticks, out of `count`, on which a scan is due
    fn due_ticks(view: &mut MobView, count: usize) -> Vec<bool> {
        (0..count).map(|_| view.scan_due()).collect()
    }

    fn presses(view: &mut MobView, count: usize) -> Vec<MobMode> {
        (0..count)
            .map(|_| {
                view.signal(ManagerSignal::MobsPressed);
                view.mode()
            })
            .collect()
    }
}

#[test]
fn the_mode_starts_at_the_setting() {
    let mut view = MobView::new(&Fixture::hostile());
    view.frame(&Frames::in_world(0));
    assert_eq!(view.mode(), MobMode::Hostile);
    assert!(view.wants_hud_lease());
}

#[test]
fn the_key_cycles_the_four_modes() {
    let mut view = MobView::new(&MobsConfig::default());
    view.frame(&Frames::in_world(0));
    assert_eq!(Fixture::presses(&mut view, 4), [MobMode::Hostile, MobMode::Friendly, MobMode::All, MobMode::Off]);
}

#[test]
fn a_mode_setting_change_applies_at_once_and_other_changes_keep_the_session_mode() {
    let mut view = Fixture::joined();
    view.signal(ManagerSignal::MobsPressed);
    assert_eq!(view.mode(), MobMode::Friendly);
    view.apply_config(&MobsConfig { range: 32, ..Fixture::hostile() });
    assert_eq!(view.mode(), MobMode::Friendly);
    view.apply_config(&MobsConfig { mode: MobMode::All, ..Fixture::hostile() });
    assert_eq!(view.mode(), MobMode::All);
}

#[test]
fn leaving_the_world_sets_the_mode_back_and_clears_the_mobs() {
    let mut view = Fixture::joined();
    view.signal(ManagerSignal::MobsPressed);
    Fixture::zombies(&mut view);
    assert_eq!(view.mobs().len(), 3);
    view.frame(&Frames::out_of_world(1));
    assert_eq!(view.mode(), MobMode::Hostile);
    assert!(view.mobs().is_empty());
    assert!(!view.wants_hud_lease());
}

#[test]
fn a_dimension_change_clears_the_mobs() {
    let mut view = Fixture::joined();
    Fixture::zombies(&mut view);
    view.frame(&FrameStatus { dimension: 1, ..Frames::in_world(1) });
    assert!(view.mobs().is_empty());
    assert_eq!(view.mode(), MobMode::Hostile);
}

#[test]
fn a_status_without_a_player_clears_the_mobs_and_keeps_the_mode() {
    let mut view = Fixture::joined();
    Fixture::zombies(&mut view);
    view.frame(&FrameStatus { has_player: false, dimension: 1, ..Frames::in_world(1) });
    assert!(view.mobs().is_empty());
    assert_eq!(view.mode(), MobMode::Hostile);
    assert!(view.wants_hud_lease());
}

#[test]
fn a_lost_hud_lease_hides_the_markers_until_it_comes_back() {
    let mut view = Fixture::joined();
    assert!(view.is_visible(Some(TopScreen::Hud)));
    view.signal(ManagerSignal::HudLeaseLost);
    assert!(!view.is_visible(Some(TopScreen::Hud)));
    assert!(!view.wants_scan());
    assert!(view.wants_hud_lease());
    view.signal(ManagerSignal::HudLeaseRestored);
    assert!(view.is_visible(Some(TopScreen::Hud)));
    assert!(view.wants_scan());
}

#[test]
fn the_markers_hide_on_pause_container_start_and_loading_only() {
    let view = Fixture::joined();
    for (screen, visible) in [
        (Some(TopScreen::Hud), true),
        (Some(TopScreen::Toast), true),
        (Some(TopScreen::Other), true),
        (None, true),
        (Some(TopScreen::Pause), false),
        (Some(TopScreen::Container), false),
        (Some(TopScreen::Start), false),
        (Some(TopScreen::Loading), false),
    ] {
        assert_eq!(view.is_visible(screen), visible, "{screen:?}");
    }
}

#[test]
fn disabled_turns_the_markers_off() {
    let mut view = Fixture::joined();
    view.signal(ManagerSignal::HudLeaseLost);
    view.signal(ManagerSignal::Disabled);
    assert_eq!(view.mode(), MobMode::Off);
    assert!(!view.wants_hud_lease());
    view.signal(ManagerSignal::MobsPressed);
    assert!(view.wants_scan());
}

#[test]
fn the_snapshot_carries_the_mobs_the_settings_and_the_colours() {
    let mut view = Fixture::joined();
    Fixture::zombies(&mut view);
    let mut out = MobSnapshot::default();
    view.snapshot_into(Some(TopScreen::Hud), &mut out);
    assert_eq!(out.mobs.len(), 3);
    assert_eq!(out.settings.mode, MobMode::Hostile);
    assert_eq!(out.hostile_color, [1.0, 0.549, 0.102, 1.0]);
    assert!(out.visible);
    view.snapshot_into(Some(TopScreen::Pause), &mut out);
    assert!(!out.visible);
}

#[test]
fn a_scan_without_a_split_is_due_every_tick() {
    let mut view = Fixture::joined();
    assert!(view.scan_due());
    Fixture::zombies(&mut view);
    assert_eq!(Fixture::due_ticks(&mut view, 6), [true; 6]);
}

#[test]
fn a_split_scan_skips_the_next_three_ticks_and_then_scans() {
    let mut view = Fixture::joined();
    assert!(view.scan_due());
    Fixture::split_scan(&mut view);
    assert_eq!(MobView::SPLIT_SCAN_EVERY_TICKS, 4);
    assert_eq!(Fixture::due_ticks(&mut view, 5), [false, false, false, true, true]);
    Fixture::split_scan(&mut view);
    assert_eq!(Fixture::due_ticks(&mut view, 4), [false, false, false, true]);
}

#[test]
fn a_mode_change_scans_at_once() {
    let mut view = Fixture::joined();
    Fixture::split_scan(&mut view);
    assert!(!view.scan_due());
    view.signal(ManagerSignal::MobsPressed);
    assert!(view.scan_due());
    Fixture::split_scan(&mut view);
    assert!(!view.scan_due());
    view.apply_config(&MobsConfig { mode: MobMode::All, ..Fixture::hostile() });
    assert!(view.scan_due());
}

#[test]
fn a_dimension_change_or_a_new_world_scans_at_once() {
    let mut view = Fixture::joined();
    Fixture::split_scan(&mut view);
    assert!(!view.scan_due());
    view.frame(&FrameStatus { dimension: 1, ..Frames::in_world(1) });
    assert!(view.scan_due());
    Fixture::split_scan(&mut view);
    view.frame(&Frames::out_of_world(2));
    view.frame(&Frames::in_world(3));
    assert!(view.scan_due());
}

#[test]
fn nothing_is_due_while_the_markers_do_not_want_a_scan() {
    let mut view = MobView::new(&MobsConfig::default());
    view.frame(&Frames::in_world(0));
    assert!(!view.scan_due());
    view.signal(ManagerSignal::MobsPressed);
    assert!(view.scan_due());
    view.signal(ManagerSignal::HudLeaseLost);
    assert!(!view.scan_due());
}

#[test]
fn a_scan_that_cannot_run_clears_the_mobs_and_the_throttle() {
    let mut view = Fixture::joined();
    Fixture::split_scan(&mut view);
    assert!(!view.mobs().is_empty());
    view.clear_mobs();
    assert!(view.mobs().is_empty());
    assert!(view.scan_due());
}
