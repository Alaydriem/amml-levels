use levels_core::services::MobProjector;
use levels_core::structs::mobs::{MobCamera, ScreenSize};
use levels_core::structs::world::Vec3f;

const SCREEN: ScreenSize = ScreenSize { width: 800.0, height: 600.0 };

struct Fixture;

impl Fixture {
    fn p(x: f32, y: f32, z: f32) -> Vec3f {
        Vec3f { x, y, z }
    }

    // glm-style right-handed perspective(fov_y = 90 degrees, aspect = 1), by columns.
    fn camera_at(position: Vec3f) -> MobCamera {
        let (near, far) = (0.1_f32, 1000.0_f32);
        let clip = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, -(far + near) / (far - near), -1.0],
            [0.0, 0.0, -2.0 * far * near / (far - near), 0.0],
        ];
        MobCamera { position, clip }
    }
}

#[test]
fn point_ahead_is_centre() {
    let cam = Fixture::camera_at(Fixture::p(100.0, 64.0, -20.0));
    let s = MobProjector::project(&cam, SCREEN, Fixture::p(100.0, 64.0, -30.0)).unwrap();
    assert!((s.x - 400.0).abs() < 0.01);
    assert!((s.y - 300.0).abs() < 0.01);
}

#[test]
fn point_right_is_right() {
    let cam = Fixture::camera_at(Fixture::p(1.0, 2.0, 3.0));
    let s = MobProjector::project(&cam, SCREEN, Fixture::p(6.0, 2.0, -7.0)).unwrap();
    assert!(s.x > 400.0);
}

#[test]
fn point_behind_is_none() {
    let cam = Fixture::camera_at(Fixture::p(1.0, 2.0, 3.0));
    assert!(MobProjector::project(&cam, SCREEN, Fixture::p(1.0, 2.0, 13.0)).is_none());
}

#[test]
fn clip_segment_both_ahead() {
    let cam = Fixture::camera_at(Fixture::p(0.0, 0.0, 0.0));
    let (a, b) = (Fixture::p(1.0, 1.0, -10.0), Fixture::p(-3.0, 0.5, -20.0));
    let (sa, sb) = MobProjector::clip_segment(&cam, SCREEN, a, b).unwrap();
    let (pa, pb) = (MobProjector::project(&cam, SCREEN, a).unwrap(), MobProjector::project(&cam, SCREEN, b).unwrap());
    assert_eq!((sa, sb), (pa, pb));
}

#[test]
fn clip_segment_crossing_near_plane_ends_on_screen() {
    let cam = Fixture::camera_at(Fixture::p(0.0, 0.0, 0.0));
    let (sa, sb) =
        MobProjector::clip_segment(&cam, SCREEN, Fixture::p(0.0, 0.0, -10.0), Fixture::p(0.0, 0.0, 10.0)).unwrap();
    for v in [sa.x, sa.y, sb.x, sb.y] {
        assert!(v.is_finite());
    }
    let cut = MobProjector::project(&cam, SCREEN, Fixture::p(0.0, 0.0, -(MobProjector::NEAR_W + 0.001))).unwrap();
    assert!((sb.x - cut.x).abs() < 0.5);
    assert!((sb.y - cut.y).abs() < 0.5);
    assert!((sa.x - 400.0).abs() < 0.01);
}

#[test]
fn clip_segment_both_behind_is_none() {
    let cam = Fixture::camera_at(Fixture::p(0.0, 0.0, 0.0));
    assert!(MobProjector::clip_segment(&cam, SCREEN, Fixture::p(0.0, 0.0, 5.0), Fixture::p(1.0, 0.0, 10.0)).is_none());
}

#[test]
fn direction_of_point_behind_points_away() {
    let cam = Fixture::camera_at(Fixture::p(0.0, 0.0, 0.0));
    let (dx, _dy) = MobProjector::direction(&cam, Fixture::p(5.0, 0.0, 10.0));
    assert!(dx > 0.0);
    let (ax, ay) = MobProjector::direction(&cam, Fixture::p(5.0, 5.0, -10.0));
    assert!(ax > 0.0 && ay < 0.0);
    let len = (ax * ax + ay * ay).sqrt();
    assert!((len - 1.0).abs() < 1e-4);
}

#[test]
fn clip_segment_off_axis_near_plane_cut() {
    let cam = Fixture::camera_at(Fixture::p(10.0, 20.0, 30.0));
    let a = Fixture::p(10.0, 20.0, 20.0);
    let b = Fixture::p(14.0, 22.0, 40.0);
    let (_, cut) = MobProjector::clip_segment(&cam, SCREEN, a, b).unwrap();
    // The point on a-b where w = -z_rel = NEAR_W, computed in f64.
    let near = f64::from(MobProjector::NEAR_W);
    let t = (10.0 - near) / 20.0;
    let (x, y) = (4.0 * t, 2.0 * t);
    let expected_x = (x / near + 1.0) / 2.0 * 800.0;
    let expected_y = (1.0 - y / near) / 2.0 * 600.0;
    assert!((f64::from(cut.x) - expected_x).abs() < 0.01, "x {} vs {}", cut.x, expected_x);
    assert!((f64::from(cut.y) - expected_y).abs() < 0.01, "y {} vs {}", cut.y, expected_y);
    assert!((cut.x - 400.0).abs() > 1.0 || (cut.y - 300.0).abs() > 1.0);
}

#[test]
fn point_above_axis_has_smaller_y() {
    let cam = Fixture::camera_at(Fixture::p(1.0, 2.0, 3.0));
    let s = MobProjector::project(&cam, SCREEN, Fixture::p(1.0, 7.0, -7.0)).unwrap();
    assert!(s.y < 300.0);
}
