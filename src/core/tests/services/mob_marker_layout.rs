use levels_core::config::MobsConfig;
use levels_core::services::{MobMarkerLayout, MobNames};
use levels_core::structs::mobs::{
    Mob, MobBounds, MobCamera, MobDrawItem, MobGroup, MobLabelMode, MobMode, MobViewSettings, ScreenPoint, ScreenSize,
};
use levels_core::structs::world::Vec3f;

const SCREEN: ScreenSize = ScreenSize { width: 800.0, height: 600.0 };
const ZOMBIE: u32 = 0x30B20;
const COW: u32 = 0x130B;

struct Fixture;

impl Fixture {
    fn p(x: f32, y: f32, z: f32) -> Vec3f {
        Vec3f { x, y, z }
    }

    // Camera at the origin looking down -z, 90 degree fov, aspect 1.
    fn camera() -> MobCamera {
        let (near, far) = (0.1_f32, 1000.0_f32);
        let clip = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, -(far + near) / (far - near), -1.0],
            [0.0, 0.0, -2.0 * far * near / (far - near), 0.0],
        ];
        MobCamera { position: Self::p(0.0, 0.0, 0.0), clip }
    }

    fn mob_at(x: f32, y: f32, z: f32, group: MobGroup) -> Mob {
        let actor_type = if group == MobGroup::Hostile { ZOMBIE } else { COW };
        Mob { bounds: MobBounds::cube(Self::p(x, y, z), 0.5), actor_type, group }
    }

    fn settings(mode: MobMode, labels: MobLabelMode) -> MobViewSettings {
        MobViewSettings { mode, labels, label_range: 32.0, max_labels: 8, edge_arrows: true, max_arrows: 8 }
    }

    fn build(mobs: &[Mob], s: &MobViewSettings) -> Vec<MobDrawItem> {
        MobMarkerLayout::new().build(mobs, Some(&Self::camera()), SCREEN, s).to_vec()
    }

    fn count(items: &[MobDrawItem], f: impl Fn(&MobDrawItem) -> bool) -> usize {
        items.iter().filter(|i| f(i)).count()
    }

    fn lines(i: &MobDrawItem) -> bool {
        matches!(i, MobDrawItem::Line { .. })
    }

    fn diamonds(i: &MobDrawItem) -> bool {
        matches!(i, MobDrawItem::Diamond { .. })
    }

    fn labels(i: &MobDrawItem) -> bool {
        matches!(i, MobDrawItem::Label { .. })
    }

    fn arrows(i: &MobDrawItem) -> bool {
        matches!(i, MobDrawItem::Arrow { .. })
    }

    fn label_texts(items: &[MobDrawItem]) -> Vec<String> {
        items
            .iter()
            .filter_map(|i| {
                if let MobDrawItem::Label { actor_type, distance, .. } = i {
                    let mut text = String::new();
                    MobNames::label(*actor_type, *distance, &mut text);
                    Some(text)
                } else {
                    None
                }
            })
            .collect()
    }

    fn only_arrow(items: &[MobDrawItem]) -> (ScreenPoint, (f32, f32)) {
        let all: Vec<_> = items
            .iter()
            .filter_map(|i| if let MobDrawItem::Arrow { at, dir, .. } = i { Some((*at, *dir)) } else { None })
            .collect();
        assert_eq!(all.len(), 1);
        all[0]
    }
}

#[test]
fn off_gives_nothing() {
    let mobs = [Fixture::mob_at(0.0, 0.0, -5.0, MobGroup::Hostile)];
    let s = Fixture::settings(MobMode::Off, MobLabelMode::Aimed);
    assert!(MobMarkerLayout::new().build(&mobs, Some(&Fixture::camera()), SCREEN, &s).is_empty());
}

#[test]
fn no_camera_gives_nothing() {
    let mobs = [Fixture::mob_at(0.0, 0.0, -5.0, MobGroup::Hostile)];
    let mut layout = MobMarkerLayout::new();
    assert!(layout.build(&mobs, None, SCREEN, &Fixture::settings(MobMode::All, MobLabelMode::Aimed)).is_empty());
}

#[test]
fn a_second_build_gives_only_its_own_items() {
    let mut layout = MobMarkerLayout::new();
    let s = Fixture::settings(MobMode::Hostile, MobLabelMode::None);
    let mobs = [Fixture::mob_at(0.0, 0.0, -5.0, MobGroup::Hostile)];
    let first = layout.build(&mobs, Some(&Fixture::camera()), SCREEN, &s).len();
    let second = layout.build(&[], Some(&Fixture::camera()), SCREEN, &s).len();
    assert_eq!((first, second), (12, 0));
}

#[test]
fn hostile_box_has_12_lines() {
    let items = Fixture::build(
        &[Fixture::mob_at(0.0, 0.0, -5.0, MobGroup::Hostile)],
        &Fixture::settings(MobMode::Hostile, MobLabelMode::None),
    );
    assert_eq!(Fixture::count(&items, Fixture::lines), 12);
}

#[test]
fn friendly_box_has_24_bracket_lines() {
    let items = Fixture::build(
        &[Fixture::mob_at(0.0, 0.0, -5.0, MobGroup::Friendly)],
        &Fixture::settings(MobMode::Friendly, MobLabelMode::None),
    );
    assert_eq!(Fixture::count(&items, Fixture::lines), 24);
}

#[test]
fn hostile_mode_hides_friendly_but_all_shows_both() {
    let mobs =
        [Fixture::mob_at(-1.0, 0.0, -5.0, MobGroup::Hostile), Fixture::mob_at(1.0, 0.0, -5.0, MobGroup::Friendly)];
    let items = Fixture::build(&mobs, &Fixture::settings(MobMode::Hostile, MobLabelMode::None));
    assert_eq!(Fixture::count(&items, Fixture::lines), 12);
    let items = Fixture::build(&mobs, &Fixture::settings(MobMode::All, MobLabelMode::None));
    assert_eq!(Fixture::count(&items, Fixture::lines), 36);
}

#[test]
fn far_mob_is_diamond() {
    let items = Fixture::build(
        &[Fixture::mob_at(0.0, 0.0, -200.0, MobGroup::Hostile)],
        &Fixture::settings(MobMode::All, MobLabelMode::None),
    );
    assert_eq!(Fixture::count(&items, Fixture::diamonds), 1);
    assert_eq!(Fixture::count(&items, Fixture::lines), 0);
}

#[test]
fn aimed_labels_only_centre_mob() {
    let mobs =
        [Fixture::mob_at(0.2, 0.0, -10.0, MobGroup::Hostile), Fixture::mob_at(8.0, 0.0, -10.0, MobGroup::Hostile)];
    let items = Fixture::build(&mobs, &Fixture::settings(MobMode::All, MobLabelMode::Aimed));
    assert_eq!(Fixture::label_texts(&items), vec!["Zombie \u{b7} 10m".to_string()]);
}

#[test]
fn aimed_ignores_mob_outside_radius() {
    // 0.3 * 800 = 240 points from the centre is ndc 0.6, so 6 blocks at 10 m
    let items = Fixture::build(
        &[Fixture::mob_at(6.0, 0.0, -10.0, MobGroup::Hostile)],
        &Fixture::settings(MobMode::All, MobLabelMode::Aimed),
    );
    assert_eq!(Fixture::count(&items, Fixture::labels), 0);
}

#[test]
fn near_labels_cap_and_range() {
    let mobs: Vec<Mob> = (0..12).map(|i| Fixture::mob_at(0.0, 0.0, -(5.0 + i as f32), MobGroup::Hostile)).collect();
    let items = Fixture::build(&mobs, &Fixture::settings(MobMode::All, MobLabelMode::Near));
    let expected: Vec<String> = (0..8).map(|i| format!("Zombie \u{b7} {}m", 5 + i)).collect();
    assert_eq!(Fixture::label_texts(&items), expected);
}

#[test]
fn near_labels_skip_mobs_beyond_label_range() {
    let items = Fixture::build(
        &[Fixture::mob_at(0.0, 0.0, -40.0, MobGroup::Hostile)],
        &Fixture::settings(MobMode::All, MobLabelMode::Near),
    );
    assert_eq!(Fixture::count(&items, Fixture::labels), 0);
}

#[test]
fn none_gives_no_labels() {
    let items = Fixture::build(
        &[Fixture::mob_at(0.0, 0.0, -5.0, MobGroup::Hostile)],
        &Fixture::settings(MobMode::All, MobLabelMode::None),
    );
    assert_eq!(Fixture::count(&items, Fixture::labels), 0);
}

#[test]
fn off_screen_mobs_get_arrows_capped() {
    let mobs: Vec<Mob> = (0..10).map(|i| Fixture::mob_at(i as f32, 0.0, 5.0 + i as f32, MobGroup::Hostile)).collect();
    let items = Fixture::build(&mobs, &Fixture::settings(MobMode::All, MobLabelMode::None));
    assert_eq!(Fixture::count(&items, Fixture::arrows), 8);
    for item in &items {
        if let MobDrawItem::Arrow { at, .. } = item {
            assert!(at.x >= 0.0 && at.x <= SCREEN.width && at.y >= 0.0 && at.y <= SCREEN.height);
        }
    }
}

#[test]
fn arrow_sits_on_the_edge_margin_towards_the_mob() {
    let items = Fixture::build(
        &[Fixture::mob_at(30.0, 0.0, -5.0, MobGroup::Hostile)],
        &Fixture::settings(MobMode::All, MobLabelMode::None),
    );
    let (at, dir) = Fixture::only_arrow(&items);
    assert!((at.x - (SCREEN.width - MobMarkerLayout::EDGE_MARGIN)).abs() < 0.01);
    assert!((at.y - 300.0).abs() < 0.01);
    assert!((dir.0 - 1.0).abs() < 0.01);
}

#[test]
fn arrows_off_gives_none() {
    let mut s = Fixture::settings(MobMode::All, MobLabelMode::None);
    s.edge_arrows = false;
    let items = Fixture::build(&[Fixture::mob_at(0.0, 0.0, 10.0, MobGroup::Hostile)], &s);
    assert_eq!(Fixture::count(&items, Fixture::arrows), 0);
}

#[test]
fn partly_behind_camera_makes_no_stray_lines() {
    // One block in front of the camera and one behind it.
    let bounds = MobBounds { min: Fixture::p(-0.5, -0.5, -1.0), max: Fixture::p(0.5, 0.5, 1.0) };
    let mob = Mob { bounds, actor_type: ZOMBIE, group: MobGroup::Hostile };
    let items = Fixture::build(&[mob], &Fixture::settings(MobMode::All, MobLabelMode::None));
    assert!(Fixture::count(&items, Fixture::lines) > 0);
    let (w, h) = (SCREEN.width * 10.0, SCREEN.height * 10.0);
    for item in &items {
        if let MobDrawItem::Line { a, b, .. } = item {
            for pt in [a, b] {
                assert!(pt.x.is_finite() && pt.y.is_finite());
                assert!(pt.x.abs() <= w && pt.y.abs() <= h, "stray line end {pt:?}");
            }
        }
    }
}

#[test]
fn arrow_for_mob_above_the_view_sits_at_the_top() {
    let items = Fixture::build(
        &[Fixture::mob_at(0.0, 30.0, -5.0, MobGroup::Hostile)],
        &Fixture::settings(MobMode::All, MobLabelMode::None),
    );
    let (at, dir) = Fixture::only_arrow(&items);
    assert!((at.y - MobMarkerLayout::EDGE_MARGIN).abs() < 0.01);
    assert!((at.x - 400.0).abs() < 0.01);
    assert!(dir.1 < 0.0);
}

#[test]
fn arrow_for_mob_behind_and_right_points_right() {
    let items = Fixture::build(
        &[Fixture::mob_at(5.0, 0.0, 10.0, MobGroup::Hostile)],
        &Fixture::settings(MobMode::All, MobLabelMode::None),
    );
    let (at, dir) = Fixture::only_arrow(&items);
    assert!((at.x - (SCREEN.width - MobMarkerLayout::EDGE_MARGIN)).abs() < 0.01);
    assert!(dir.0 > 0.0);
}

#[test]
fn box_budget_boxes_nearest_and_diamonds_rest() {
    // 100 hostile mobs in a row at growing distance, all on screen and large enough for a box.
    let mobs: Vec<Mob> =
        (0..100).map(|i| Fixture::mob_at(0.0, 0.0, -(3.0 + i as f32 * 0.05), MobGroup::Hostile)).collect();
    let s = Fixture::settings(MobMode::Hostile, MobLabelMode::None);
    let items = Fixture::build(&mobs, &s);
    assert_eq!(Fixture::count(&items, Fixture::lines), MobMarkerLayout::MAX_BOXES * 12);
    assert_eq!(Fixture::count(&items, Fixture::diamonds), 100 - MobMarkerLayout::MAX_BOXES);

    // The nearest 64 are boxed: the same scene with only those 64 gives the same lines.
    let near = Fixture::build(&mobs[..MobMarkerLayout::MAX_BOXES], &s);
    let line_items = |v: &[MobDrawItem]| v.iter().filter(|i| Fixture::lines(i)).cloned().collect::<Vec<_>>();
    assert_eq!(line_items(&items), line_items(&near));
}

#[test]
fn the_buffers_never_grow_past_their_bounds() {
    // The worst scene: more mobs than the layout reads, half in front and half behind, all friendly (24 lines a box).
    let mobs: Vec<Mob> = (0..MobMarkerLayout::MAX_SHOWN + 100)
        .map(|i| {
            let z = if i % 2 == 0 { -(3.0 + (i % 50) as f32) } else { 3.0 + (i % 50) as f32 };
            Fixture::mob_at((i % 7) as f32 - 3.0, 0.0, z, MobGroup::Friendly)
        })
        .collect();
    let mut s = Fixture::settings(MobMode::All, MobLabelMode::Near);
    s.label_range = 1000.0;
    s.max_labels = 1000;
    s.max_arrows = 1000;
    let mut layout = MobMarkerLayout::new();
    let capacity = layout.item_capacity();
    let items = layout.build(&mobs, Some(&Fixture::camera()), SCREEN, &s).to_vec();
    assert!(items.len() <= MobMarkerLayout::MAX_ITEMS);
    assert_eq!(Fixture::count(&items, Fixture::arrows), MobMarkerLayout::MAX_ARROWS);
    assert_eq!(Fixture::count(&items, Fixture::labels), MobMarkerLayout::MAX_LABELS);
    assert_eq!(Fixture::count(&items, Fixture::lines), MobMarkerLayout::MAX_BOXES * MobMarkerLayout::LINES_PER_BOX);
    assert_eq!(layout.item_capacity(), capacity);
}

#[test]
fn view_settings_come_from_the_config_and_the_mode() {
    let config = MobsConfig {
        labels: MobLabelMode::Near,
        label_range: 40,
        max_labels: 5,
        edge_arrows: false,
        max_arrows: 3,
        ..MobsConfig::default()
    };
    let s = MobViewSettings::from_config(&config, MobMode::Friendly);
    assert_eq!(
        s,
        MobViewSettings {
            mode: MobMode::Friendly,
            labels: MobLabelMode::Near,
            label_range: 40.0,
            max_labels: 5,
            edge_arrows: false,
            max_arrows: 3,
        }
    );
}

#[test]
fn many_side_mobs_in_front_of_the_camera_stay_within_the_bounds() {
    // In front of the camera but far to the side: off screen, yet their boxes reach the near plane clip.
    let mobs: Vec<Mob> = (0..MobMarkerLayout::MAX_SHOWN)
        .map(|i| Fixture::mob_at(100.0 + (i % 5) as f32, 0.0, -5.0, MobGroup::Friendly))
        .collect();
    let mut layout = MobMarkerLayout::new();
    let capacity = layout.item_capacity();
    let s = Fixture::settings(MobMode::All, MobLabelMode::Near);
    let items = layout.build(&mobs, Some(&Fixture::camera()), SCREEN, &s).to_vec();
    assert!(items.len() <= MobMarkerLayout::MAX_ITEMS);
    assert_eq!(Fixture::count(&items, Fixture::lines), MobMarkerLayout::MAX_BOXES * MobMarkerLayout::LINES_PER_BOX);
    assert_eq!(layout.item_capacity(), capacity);
}

#[test]
fn near_mobs_behind_and_beside_the_view_do_not_take_boxes_from_an_on_screen_mob() {
    let mut mobs: Vec<Mob> =
        (0..80).map(|i| Fixture::mob_at(0.0, 0.0, 2.0 + i as f32 * 0.01, MobGroup::Hostile)).collect();
    mobs.extend((0..80).map(|i| Fixture::mob_at(100.0, 0.0, -1.0 - i as f32 * 0.01, MobGroup::Hostile)));
    mobs.push(Fixture::mob_at(0.0, 0.0, -10.0, MobGroup::Hostile));
    let items = Fixture::build(&mobs, &Fixture::settings(MobMode::All, MobLabelMode::None));
    let centre_lines = items
        .iter()
        .filter(|i| matches!(i, MobDrawItem::Line { a, .. } if (a.x - SCREEN.width / 2.0).abs() < 100.0))
        .count();
    assert_eq!(centre_lines, 12);
    assert_eq!(Fixture::count(&items, Fixture::diamonds), 0);
}
