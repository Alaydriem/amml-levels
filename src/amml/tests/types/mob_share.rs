use alaydriem_levels::types::MobShare;
use levels_core::structs::mobs::{Mob, MobBounds, MobCamera, MobGroup, MobSnapshot};
use levels_core::structs::world::Vec3f;

struct Fixture;

impl Fixture {
    fn snapshot() -> MobSnapshot {
        let centre = Vec3f { x: 0.0, y: 0.0, z: -5.0 };
        let mob = Mob { bounds: MobBounds::cube(centre, 0.5), actor_type: 0x30B20, group: MobGroup::Hostile };
        MobSnapshot { mobs: vec![mob], visible: true, ..MobSnapshot::default() }
    }

    fn camera() -> MobCamera {
        MobCamera { position: Vec3f { x: 0.0, y: 0.0, z: 0.0 }, clip: [[0.0; 4]; 4] }
    }
}

#[test]
fn clear_hides_the_markers_and_drops_the_camera() {
    let share = MobShare::new();
    assert!(share.publish(&Fixture::snapshot()));
    share.set_camera(Some(Fixture::camera()));
    share.set_active(true);
    let mut copy = MobSnapshot::default();
    assert!(share.copy_into(&mut copy));
    assert_eq!(copy, Fixture::snapshot());

    share.clear();

    assert!(!share.snapshot().visible);
    assert!(share.snapshot().mobs.is_empty());
    assert!(share.camera().is_none());
    assert!(!share.is_active());
}

#[test]
fn a_camera_copy_gives_the_published_camera() {
    let share = MobShare::new();
    share.set_camera(Some(Fixture::camera()));
    let mut out = None;
    assert!(share.copy_camera_into(&mut out));
    assert_eq!(out, Some(Fixture::camera()));
}

#[test]
fn turning_the_markers_off_drops_the_camera() {
    let share = MobShare::new();
    share.set_active(true);
    share.set_camera(Some(Fixture::camera()));
    assert!(share.camera().is_some());
    share.set_active(false);
    assert!(share.camera().is_none());
    assert!(!share.is_active());
}

#[test]
fn keeping_the_markers_on_keeps_the_camera() {
    let share = MobShare::new();
    share.set_active(true);
    share.set_camera(Some(Fixture::camera()));
    share.set_active(true);
    assert!(share.camera().is_some());
}
