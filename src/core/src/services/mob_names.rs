use std::fmt::Write;

use crate::services::ActorKinds;
use crate::structs::info::ActorClass;
use crate::structs::mobs::MobGroup;

pub struct MobNames;

impl MobNames {
    // English names for identifiers that title case would spell badly
    const OVERRIDES: [(&'static str, &'static str); 6] = [
        ("villager_v2", "Villager"),
        ("zombie_villager_v2", "Zombie Villager"),
        ("evocation_illager", "Evoker"),
        ("zombie_pigman", "Zombified Piglin"),
        ("tropicalfish", "Tropical Fish"),
        ("npc", "NPC"),
    ];

    // Hostile or friendly group of a mob, or None when the actor is not a mob.
    // Players count as a (friendly) mob only when `players` is true.
    pub fn group(actor_type: u32, players: bool) -> Option<MobGroup> {
        match ActorKinds::classify(actor_type) {
            ActorClass::Hostile => Some(MobGroup::Hostile),
            ActorClass::Passive => Some(MobGroup::Friendly),
            ActorClass::Player => players.then_some(MobGroup::Friendly),
            ActorClass::Other => None,
        }
    }

    pub fn display_name(actor_type: u32, out: &mut String) {
        out.clear();
        let Some(id) = ActorKinds::name(actor_type) else {
            let kind = (actor_type & 0xFF) as u8;
            let _ = write!(out, "Mob 0x{kind:02X}");
            return;
        };
        if let Some((_, name)) = Self::OVERRIDES.iter().find(|(key, _)| *key == id) {
            out.push_str(name);
            return;
        }
        for (i, word) in id.split('_').enumerate() {
            if i > 0 {
                out.push(' ');
            }
            let mut chars = word.chars();
            if let Some(first) = chars.next() {
                out.extend(first.to_uppercase());
                out.push_str(chars.as_str());
            }
        }
    }

    pub fn label(actor_type: u32, distance: f32, out: &mut String) {
        Self::display_name(actor_type, out);
        let _ = write!(out, " \u{b7} {distance:.0}m");
    }
}
