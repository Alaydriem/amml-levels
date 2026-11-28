use levels_core::services::MobScanPlanner;
use levels_core::structs::info::ActorSample;
use levels_core::structs::mobs::MobBounds;
use levels_core::structs::world::Vec3f;

const ZOMBIE: u32 = 0x30B20;
const COW: u32 = 0x130B;
const ITEM: u32 = 0x40;

struct Fixture;

impl Fixture {
    fn p(x: f32, y: f32, z: f32) -> Vec3f {
        Vec3f { x, y, z }
    }

    fn sample_at(x: f32, y: f32, z: f32, actor_type: u32) -> ActorSample {
        Self::sample(x, y, z, 0.3, actor_type)
    }

    fn sample(x: f32, y: f32, z: f32, half: f32, actor_type: u32) -> ActorSample {
        let bounds = MobBounds::cube(Self::p(x, y, z), half);
        ActorSample { min: bounds.min, max: bounds.max, actor_type, is_local_player: false }
    }

    fn meets(actor: &ActorSample, area: &MobBounds) -> bool {
        actor.min.x <= area.max.x
            && actor.max.x >= area.min.x
            && actor.min.y <= area.max.y
            && actor.max.y >= area.min.y
            && actor.min.z <= area.max.z
            && actor.max.z >= area.min.z
    }

    // Scans `actors` with a query that returns the actors meeting the box, at most MAX_ACTORS.
    fn run(actors: &[ActorSample], centre: Vec3f, range: f32) -> (MobScanPlanner, usize) {
        let mut planner = MobScanPlanner::new();
        let mut calls = 0;
        let mut query = |area: MobBounds, out: &mut [ActorSample]| -> usize {
            calls += 1;
            let mut n = 0;
            for actor in actors.iter().filter(|a| Self::meets(a, &area)).take(MobScanPlanner::MAX_ACTORS) {
                out[n] = *actor;
                n += 1;
            }
            n
        };
        planner.scan(centre, range, false, &mut query);
        (planner, calls)
    }

    // A scan where every query is full and every box is new, so the split goes to the depth limit.
    fn run_always_full(planner: &mut MobScanPlanner) -> usize {
        let mut next = 0.0_f32;
        let mut calls = 0;
        let mut query = |_: MobBounds, out: &mut [ActorSample]| {
            calls += 1;
            for slot in out.iter_mut() {
                next += 1.0;
                *slot = Self::sample_at(next, 0.0, 0.0, ZOMBIE);
            }
            out.len()
        };
        planner.scan(Vec3f::default(), 64.0, false, &mut query);
        calls
    }
}

#[test]
fn small_area_one_query() {
    let actors = [
        Fixture::sample_at(1.0, 0.0, 1.0, ZOMBIE),
        Fixture::sample_at(2.0, 0.0, 2.0, ZOMBIE),
        Fixture::sample_at(3.0, 0.0, 3.0, ZOMBIE),
    ];
    let (planner, calls) = Fixture::run(&actors, Fixture::p(0.0, 0.0, 0.0), 16.0);
    assert_eq!(planner.mobs().len(), 3);
    assert!(!planner.is_capped());
    assert_eq!(calls, 1);
}

#[test]
fn local_player_and_items_dropped() {
    let mut me = Fixture::sample_at(0.0, 0.0, 0.0, 0x13F);
    me.is_local_player = true;
    let actors = [me, Fixture::sample(1.0, 0.0, 1.0, 0.1, ITEM), Fixture::sample_at(2.0, 0.0, 2.0, COW)];
    let mut planner = MobScanPlanner::new();
    let mut query = |_: MobBounds, out: &mut [ActorSample]| {
        out[..actors.len()].copy_from_slice(&actors);
        actors.len()
    };
    planner.scan(Fixture::p(0.0, 0.0, 0.0), 16.0, true, &mut query);
    assert_eq!(planner.mobs().len(), 1);
    assert_eq!(planner.mobs()[0].actor_type, COW);
}

#[test]
fn full_cube_splits_and_dedupes() {
    let mut actors = Vec::new();
    for i in 0..299 {
        let x = -95.0 + (i % 10) as f32 * 19.0 + 0.25;
        let y = -95.0 + ((i / 10) % 10) as f32 * 19.0 + 0.25;
        let z = -89.75 + (i / 100) as f32 * 60.0;
        actors.push(Fixture::sample(x, y, z, 0.1, ZOMBIE));
    }
    // sits on the x = 0 split plane, so two parts return it
    actors.push(Fixture::sample_at(0.0, 10.0, 10.0, ZOMBIE));
    let (planner, calls) = Fixture::run(&actors, Fixture::p(0.0, 0.0, 0.0), 100.0);
    assert_eq!(planner.mobs().len(), 300);
    assert!(!planner.is_capped());
    assert_eq!(calls, 9);
}

#[test]
fn depth_limit_sets_capped() {
    let actors: Vec<ActorSample> =
        (0..2000).map(|i| Fixture::sample(10.3 + i as f32 * 0.0001, 10.3, 10.3, 0.00001, ZOMBIE)).collect();
    let (planner, calls) = Fixture::run(&actors, Fixture::p(0.0, 0.0, 0.0), 100.0);
    assert!(planner.is_capped());
    assert!(!planner.mobs().is_empty());
    assert!(calls <= 1 + 8 + 64 + 512);
}

#[test]
fn the_range_is_a_cube_up_and_down_too() {
    let actors = [Fixture::sample_at(0.0, 15.0, 0.0, ZOMBIE), Fixture::sample_at(0.0, 17.0, 0.0, ZOMBIE)];
    let (planner, _) = Fixture::run(&actors, Fixture::p(0.0, 0.0, 0.0), 16.0);
    assert_eq!(planner.mobs().len(), 1);
    assert_eq!(planner.mobs()[0].bounds.centre().y, 15.0);
}

#[test]
fn single_query_keeps_identical_boxes() {
    let actors = [Fixture::sample_at(1.0, 0.0, 1.0, ZOMBIE), Fixture::sample_at(1.0, 0.0, 1.0, ZOMBIE)];
    let (planner, calls) = Fixture::run(&actors, Fixture::p(0.0, 0.0, 0.0), 16.0);
    assert_eq!(calls, 1);
    assert_eq!(planner.mobs().len(), 2);
}

#[test]
fn the_mob_list_stops_at_max_mobs_and_is_capped() {
    let mut planner = MobScanPlanner::new();
    Fixture::run_always_full(&mut planner);
    assert_eq!(planner.mobs().len(), MobScanPlanner::MAX_MOBS);
    assert!(planner.is_capped());
}

#[test]
fn the_query_count_stops_growing_once_the_list_is_full() {
    let mut planner = MobScanPlanner::new();
    let calls = Fixture::run_always_full(&mut planner);
    // the root, one box per depth below it, then the leaves that fill the list
    let leaves = MobScanPlanner::MAX_MOBS / MobScanPlanner::MAX_ACTORS;
    assert_eq!(calls, usize::from(MobScanPlanner::MAX_DEPTH) + leaves);
    assert!(calls < 1 + 8 + 64 + 512);
}

#[test]
fn clear_empties_the_list_and_the_cap() {
    let mut planner = MobScanPlanner::new();
    Fixture::run_always_full(&mut planner);
    planner.clear();
    assert!(planner.mobs().is_empty() && !planner.is_capped());
}

#[test]
fn a_new_scan_starts_from_an_empty_list() {
    let mut planner = MobScanPlanner::new();
    Fixture::run_always_full(&mut planner);
    let actors = [Fixture::sample_at(1.0, 0.0, 1.0, ZOMBIE)];
    let mut query = |_: MobBounds, out: &mut [ActorSample]| {
        out[0] = actors[0];
        1
    };
    planner.scan(Fixture::p(0.0, 0.0, 0.0), 16.0, false, &mut query);
    assert_eq!(planner.mobs().len(), 1);
    assert!(!planner.is_capped());
}

#[test]
fn the_resident_bytes_do_not_grow_with_scans() {
    let mut planner = MobScanPlanner::new();
    let before = planner.resident_bytes();
    Fixture::run_always_full(&mut planner);
    assert_eq!(planner.resident_bytes(), before);
}
