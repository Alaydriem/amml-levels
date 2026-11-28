use std::collections::HashSet;

use crate::services::MobNames;
use crate::structs::info::ActorSample;
use crate::structs::mobs::{Mob, MobBounds};
use crate::structs::world::Vec3f;

// Splits a scan cube into boxes the game query can answer in full, and keeps the mobs it finds.
// The buffers are made once in `new` and reused by every scan.
pub struct MobScanPlanner {
    samples: Box<[ActorSample; Self::MAX_ACTORS]>,
    mobs: Vec<Mob>,
    // Set once the top query was full and the box was split; only then can a mob come back twice.
    split: bool,
    capped: bool,
    players: bool,
    seen: HashSet<([u32; 6], u32)>,
}

impl MobScanPlanner {
    // The most actors one query can return. A result of this size means "maybe more".
    pub const MAX_ACTORS: usize = 256;
    // The most times a full box is split into eight parts.
    pub const MAX_DEPTH: u8 = 3;
    // The most mobs one scan keeps. The scan stops querying at this size.
    pub const MAX_MOBS: usize = 2048;

    pub fn new() -> Self {
        Self {
            samples: Box::new([ActorSample::default(); Self::MAX_ACTORS]),
            mobs: Vec::with_capacity(Self::MAX_MOBS),
            split: false,
            capped: false,
            players: false,
            seen: HashSet::with_capacity(Self::MAX_MOBS),
        }
    }

    pub fn scan<F>(&mut self, centre: Vec3f, range: f32, players: bool, query: &mut F)
    where
        F: FnMut(MobBounds, &mut [ActorSample]) -> usize,
    {
        self.clear();
        self.players = players;
        self.visit(MobBounds::cube(centre, range), 0, query);
    }

    pub fn mobs(&self) -> &[Mob] {
        &self.mobs
    }

    // True when the last scan found its top query full and split the box.
    pub fn did_split(&self) -> bool {
        self.split
    }

    // True when a full box could not be split further, or the mob list is full.
    pub fn is_capped(&self) -> bool {
        self.capped
    }

    pub fn clear(&mut self) {
        self.mobs.clear();
        self.seen.clear();
        self.split = false;
        self.capped = false;
    }

    pub fn resident_bytes(&self) -> u64 {
        let own = std::mem::size_of::<Self>() + std::mem::size_of::<[ActorSample; Self::MAX_ACTORS]>();
        let mobs = self.mobs.capacity() * std::mem::size_of::<Mob>();
        // one control byte per slot beside the key
        let seen = self.seen.capacity() * (std::mem::size_of::<([u32; 6], u32)>() + 1);
        (own + mobs + seen) as u64
    }

    fn visit<F>(&mut self, area: MobBounds, depth: u8, query: &mut F)
    where
        F: FnMut(MobBounds, &mut [ActorSample]) -> usize,
    {
        if self.mobs.len() >= Self::MAX_MOBS {
            return;
        }
        let count = query(area, &mut self.samples[..]).min(Self::MAX_ACTORS);
        let full = count >= Self::MAX_ACTORS;
        if full && depth < Self::MAX_DEPTH {
            self.split = true;
            for part in area.split8() {
                self.visit(part, depth + 1, query);
                if self.mobs.len() >= Self::MAX_MOBS {
                    return;
                }
            }
            return;
        }
        if full {
            self.capped = true;
        }
        for i in 0..count {
            let actor = self.samples[i];
            self.add(actor);
        }
    }

    fn add(&mut self, actor: ActorSample) {
        if actor.is_local_player {
            return;
        }
        let Some(group) = MobNames::group(actor.actor_type, self.players) else {
            return;
        };
        if self.mobs.len() >= Self::MAX_MOBS {
            self.capped = true;
            return;
        }
        let (a, b) = (actor.min, actor.max);
        let key = [a.x, a.y, a.z, b.x, b.y, b.z].map(f32::to_bits);
        if !self.split || self.seen.insert((key, actor.actor_type)) {
            self.mobs.push(Mob { bounds: MobBounds { min: a, max: b }, actor_type: actor.actor_type, group });
        }
        if self.mobs.len() >= Self::MAX_MOBS {
            self.capped = true;
        }
    }
}

impl Default for MobScanPlanner {
    fn default() -> Self {
        Self::new()
    }
}
