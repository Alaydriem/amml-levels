use amml_api::{Aabb, ActorEntry, Vec3};
use levels_core::structs::info::ActorSample;
use levels_core::structs::world::Vec3f;

// the one place where the loader's actor entries and boxes become core types, and a core box becomes a loader box
pub struct ActorConverter;

impl ActorConverter {
    pub fn aabb(min: Vec3f, max: Vec3f) -> Aabb {
        Aabb { min: Vec3 { x: min.x, y: min.y, z: min.z }, max: Vec3 { x: max.x, y: max.y, z: max.z } }
    }

    pub fn sample(entry: &ActorEntry) -> ActorSample {
        ActorSample {
            min: Vec3f { x: entry.aabb.min.x, y: entry.aabb.min.y, z: entry.aabb.min.z },
            max: Vec3f { x: entry.aabb.max.x, y: entry.aabb.max.y, z: entry.aabb.max.z },
            actor_type: entry.actor_type.0,
            is_local_player: entry.is_local_player,
        }
    }

    // fills `samples` from `entries`, as many as the shorter of the two
    pub fn fill(entries: &[ActorEntry], samples: &mut [ActorSample]) {
        for (sample, entry) in samples.iter_mut().zip(entries) {
            *sample = Self::sample(entry);
        }
    }
}
