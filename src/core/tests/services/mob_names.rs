use levels_core::services::MobNames;
use levels_core::structs::mobs::MobGroup;

struct Fixture;

impl Fixture {
    fn name(actor_type: u32) -> String {
        let mut out = String::new();
        MobNames::display_name(actor_type, &mut out);
        out
    }
}

#[test]
fn zombie_is_hostile() {
    assert_eq!(MobNames::group(0x30B20, false), Some(MobGroup::Hostile));
}

// 0x130B: Animal type bits 0x1300 | kind 0x0B (cow)
#[test]
fn cow_is_friendly() {
    assert_eq!(MobNames::group(0x130B, false), Some(MobGroup::Friendly));
}

#[test]
fn exception_kind_is_hostile() {
    assert_eq!(MobNames::group(0x100 | 0x7B, false), Some(MobGroup::Hostile));
}

#[test]
fn non_mob_is_none() {
    assert_eq!(MobNames::group(0x40, false), None);
}

#[test]
fn player_hidden_unless_asked() {
    assert_eq!(MobNames::group(0x13F, false), None);
    assert_eq!(MobNames::group(0x13F, true), Some(MobGroup::Friendly));
}

#[test]
fn names_are_title_case() {
    assert_eq!(Fixture::name(0x30B20), "Zombie");
    assert_eq!(Fixture::name(0x0B30), "Wither Skeleton");
}

#[test]
fn player_name() {
    assert_eq!(Fixture::name(0x13F), "Player");
}

#[test]
fn unknown_name() {
    assert_eq!(Fixture::name(0x1FE), "Mob 0xFE");
}

#[test]
fn internal_names_get_english_overrides() {
    for (kind, name) in [
        (0x73, "Villager"),
        (0x74, "Zombie Villager"),
        (0x68, "Evoker"),
        (0x24, "Zombified Piglin"),
        (0x6F, "Tropical Fish"),
        (0x33, "NPC"),
    ] {
        assert_eq!(Fixture::name(0x100 | kind), name);
    }
}

#[test]
fn the_label_has_the_name_and_the_whole_metres() {
    let mut out = String::from("old");
    MobNames::label(0x30B20, 12.4, &mut out);
    assert_eq!(out, "Zombie · 12m");
}
