use levels_core::structs::mobs::{MobGroup, MobMode};

#[test]
fn mob_mode_cycles_off_hostile_friendly_all_off() {
    let mut mode = MobMode::Off;
    let mut seen = Vec::new();
    for _ in 0..4 {
        mode = mode.next();
        seen.push(mode);
    }
    assert_eq!(seen, [MobMode::Hostile, MobMode::Friendly, MobMode::All, MobMode::Off]);
}

#[test]
fn mob_mode_shows_its_groups() {
    assert!(MobMode::Hostile.shows(MobGroup::Hostile) && !MobMode::Hostile.shows(MobGroup::Friendly));
    assert!(MobMode::Friendly.shows(MobGroup::Friendly) && !MobMode::Friendly.shows(MobGroup::Hostile));
    assert!(MobMode::All.shows(MobGroup::Hostile) && MobMode::All.shows(MobGroup::Friendly));
    assert!(!MobMode::Off.shows(MobGroup::Hostile) && !MobMode::Off.shows(MobGroup::Friendly));
}
