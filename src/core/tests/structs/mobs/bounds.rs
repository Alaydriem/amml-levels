use levels_core::structs::mobs::MobBounds;
use levels_core::structs::world::Vec3f;

#[test]
fn centre_and_corners() {
    let b = MobBounds::cube(Vec3f { x: 1.0, y: 2.0, z: 3.0 }, 0.5);
    assert_eq!(b.centre(), Vec3f { x: 1.0, y: 2.0, z: 3.0 });
    let corners = b.corners();
    assert_eq!(corners.len(), 8);
    for (i, c) in corners.iter().enumerate() {
        assert!(!corners[..i].contains(c));
        assert!((c.x - 1.0).abs() == 0.5 && (c.y - 2.0).abs() == 0.5 && (c.z - 3.0).abs() == 0.5);
    }
}

#[test]
fn split8_covers_cube() {
    let cube = MobBounds::cube(Vec3f { x: 0.0, y: 10.0, z: -4.0 }, 1.0);
    let parts = cube.split8();
    let mut lo = parts[0].min;
    let mut hi = parts[0].max;
    for p in &parts {
        assert!((p.max.x - p.min.x - 1.0).abs() < 1e-6);
        assert!((p.max.y - p.min.y - 1.0).abs() < 1e-6);
        assert!((p.max.z - p.min.z - 1.0).abs() < 1e-6);
        lo = Vec3f { x: lo.x.min(p.min.x), y: lo.y.min(p.min.y), z: lo.z.min(p.min.z) };
        hi = Vec3f { x: hi.x.max(p.max.x), y: hi.y.max(p.max.y), z: hi.z.max(p.max.z) };
    }
    assert_eq!(lo, cube.min);
    assert_eq!(hi, cube.max);
    for (i, p) in parts.iter().enumerate() {
        assert!(!parts[..i].iter().any(|q| q.centre() == p.centre()));
    }
}
