use levels_core::structs::world::Vec3f;

#[test]
fn distance_is_euclidean() {
    let a = Vec3f { x: 0.0, y: 0.0, z: 0.0 };
    let b = Vec3f { x: 3.0, y: 4.0, z: 0.0 };
    assert!((a.distance(b) - 5.0).abs() < 1e-6);
}
