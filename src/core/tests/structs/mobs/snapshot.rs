use levels_core::config::MobsConfig;
use levels_core::structs::mobs::{Mob, MobBounds, MobGroup, MobMode, MobSnapshot, MobViewSettings};
use levels_core::structs::world::Vec3f;

struct Fixture;

impl Fixture {
    fn mobs(count: usize) -> Vec<Mob> {
        let bounds = MobBounds::cube(Vec3f::default(), 0.3);
        vec![Mob { bounds, actor_type: 0x30B20, group: MobGroup::Hostile }; count]
    }

    fn snapshot_of(count: usize) -> MobSnapshot {
        MobSnapshot { mobs: Fixture::mobs(count), visible: true, ..MobSnapshot::default() }
    }
}

#[test]
fn the_default_takes_its_settings_and_colours_from_the_default_config() {
    let config = MobsConfig::default();
    let snapshot = MobSnapshot::default();
    assert!(snapshot.mobs.is_empty());
    assert!(!snapshot.visible);
    assert_eq!(snapshot.settings, MobViewSettings::from_config(&config, MobMode::Off));
    assert_eq!(snapshot.hostile_color, config.hostile_color);
    assert_eq!(snapshot.friendly_color, config.friendly_color);
}

#[test]
fn copying_keeps_the_capacity_for_the_same_size_or_a_smaller_one() {
    let mut target = MobSnapshot::default();
    target.copy_from(&Fixture::snapshot_of(64));
    let capacity = target.mobs.capacity();
    assert!(capacity >= 64);
    target.copy_from(&Fixture::snapshot_of(64));
    assert_eq!(target.mobs.capacity(), capacity);
    target.copy_from(&Fixture::snapshot_of(8));
    assert_eq!(target.mobs.len(), 8);
    assert_eq!(target.mobs.capacity(), capacity);
    assert!(target.visible);
}
