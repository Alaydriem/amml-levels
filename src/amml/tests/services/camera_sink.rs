use alaydriem_levels::LevelsMod;
use alaydriem_levels::types::MobShare;
use amml_api::testing::FakeCanvas;
use std::sync::Arc;

use crate::support::levels_rig::{LevelsRig, MOBS};

struct Fixture;

impl Fixture {
    fn share() -> Arc<MobShare> {
        LevelsMod::mob_share().unwrap()
    }

    // the markers on, the player in the world
    fn marked() -> LevelsRig {
        let rig = LevelsRig::with_manager("");
        rig.set_client(LevelsRig::in_world());
        rig.tick();
        rig.press(MOBS);
        rig
    }

    fn canvas(clip_matrix: Option<[[f32; 4]; 4]>) -> FakeCanvas {
        FakeCanvas { camera_position: Some(LevelsRig::FEET), clip_matrix, ..FakeCanvas::default() }
    }

    // a frame whose camera position cannot be read
    fn canvas_without_position(clip_matrix: Option<[[f32; 4]; 4]>) -> FakeCanvas {
        FakeCanvas { camera_position: None, clip_matrix, ..FakeCanvas::default() }
    }
}

#[test]
fn a_frame_with_the_markers_on_stores_the_camera() {
    let rig = Fixture::marked();
    rig.render(&Fixture::canvas(Some([[1.0; 4]; 4])));
    assert_eq!(Fixture::share().camera().map(|camera| camera.position.y), Some(64.0));
}

#[test]
fn a_frame_without_a_clip_matrix_stores_no_camera_and_warns_once() {
    let rig = Fixture::marked();
    rig.render(&Fixture::canvas(None));
    rig.render(&Fixture::canvas(None));
    assert!(Fixture::share().camera().is_none());
    assert_eq!(rig.lines("warn levels: mob markers have no camera").len(), 1);
}

#[test]
fn a_frame_without_a_position_keeps_the_last_camera_and_does_not_warn() {
    let rig = Fixture::marked();
    rig.render(&Fixture::canvas(Some([[1.0; 4]; 4])));
    rig.render(&Fixture::canvas_without_position(Some([[1.0; 4]; 4])));
    rig.render(&Fixture::canvas_without_position(None));
    assert_eq!(Fixture::share().camera().map(|camera| camera.position.y), Some(64.0));
    assert!(rig.lines("warn levels: mob markers have no camera").is_empty());
}

#[test]
fn a_frame_without_a_position_before_any_camera_stores_none_and_does_not_warn() {
    let rig = Fixture::marked();
    rig.render(&Fixture::canvas_without_position(Some([[1.0; 4]; 4])));
    assert!(Fixture::share().camera().is_none());
    assert!(rig.lines("warn levels: mob markers have no camera").is_empty());
}

#[test]
fn with_the_markers_off_a_frame_stores_no_camera_and_warns_nothing() {
    let rig = LevelsRig::with_manager("");
    rig.set_client(LevelsRig::in_world());
    rig.tick();
    rig.render(&Fixture::canvas(None));
    assert!(Fixture::share().camera().is_none());
    assert!(rig.lines("warn levels: mob markers have no camera").is_empty());
}

#[test]
fn the_light_labels_still_draw_with_the_markers_on() {
    let rig = LevelsRig::turned_on();
    rig.press(MOBS);
    let canvas = rig.frame();
    assert!(!canvas.calls.borrow().is_empty());
}
