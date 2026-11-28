use std::sync::Arc;

use alaydriem_levels::services::{MobFrameHandler, MobPainter};
use alaydriem_levels::types::MobShare;
use amm_core::structs::frame::LayerKind;
use egui::{Color32, Context, RawInput, Rect};
use levels_core::config::MobsConfig;
use levels_core::structs::mobs::{Mob, MobBounds, MobCamera, MobGroup, MobMode, MobSnapshot, MobViewSettings};
use levels_core::structs::world::Vec3f;

struct Fixture;

impl Fixture {
    // camera at the origin looking down -z, 90 degree fov, aspect 1
    fn camera() -> MobCamera {
        let (near, far) = (0.1_f32, 1000.0_f32);
        let clip = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, -(far + near) / (far - near), -1.0],
            [0.0, 0.0, -2.0 * far * near / (far - near), 0.0],
        ];
        MobCamera { position: Vec3f { x: 0.0, y: 0.0, z: 0.0 }, clip }
    }

    fn zombie() -> Mob {
        let centre = Vec3f { x: 0.0, y: 0.0, z: -5.0 };
        Mob { bounds: MobBounds::cube(centre, 0.5), actor_type: 0x30B20, group: MobGroup::Hostile }
    }

    fn view(mode: MobMode, visible: bool) -> Arc<MobShare> {
        let share = MobShare::new_shared();
        let settings = MobViewSettings::from_config(&MobsConfig::default(), mode);
        let snapshot = MobSnapshot { mobs: vec![Self::zombie()], visible, settings, ..MobSnapshot::default() };
        share.publish(&snapshot);
        share.set_camera(Some(Self::camera()));
        share
    }

    // one pass of `layer`: the handler's answer and the number of shapes it painted
    fn run(handler: &mut MobFrameHandler, layer: LayerKind, width: u32, height: u32, ppp: f32) -> (Rect, usize) {
        let ctx = Context::default();
        let mut rect = Rect::EVERYTHING;
        let mut output = ctx.run_ui(RawInput::default(), |ui| {
            rect = handler.paint_layer(ui.ctx(), layer, width, height, ppp);
        });
        output.textures_delta.clear();
        (rect, output.shapes.len())
    }

    fn run_hud(handler: &mut MobFrameHandler) -> (Rect, usize) {
        Self::run(handler, LayerKind::Hud, 800, 600, 1.0)
    }
}

#[test]
fn the_overlay_layer_paints_nothing() {
    let mut handler = MobFrameHandler::new(Fixture::view(MobMode::All, true));
    let (rect, shapes) = Fixture::run(&mut handler, LayerKind::Overlay, 800, 600, 1.0);
    assert_eq!(rect, Rect::NOTHING);
    assert_eq!(shapes, 0);
}

#[test]
fn off_mode_paints_nothing() {
    let mut handler = MobFrameHandler::new(Fixture::view(MobMode::Off, true));
    let (rect, shapes) = Fixture::run_hud(&mut handler);
    assert_eq!(rect, Rect::NOTHING);
    assert_eq!(shapes, 0);
}

#[test]
fn a_hostile_mob_paints_shapes_over_the_whole_screen() {
    let mut handler = MobFrameHandler::new(Fixture::view(MobMode::All, true));
    let (rect, shapes) = Fixture::run_hud(&mut handler);
    assert_eq!(rect, Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)));
    assert!(shapes > 0);
}

#[test]
fn a_hidden_snapshot_paints_nothing() {
    let mut handler = MobFrameHandler::new(Fixture::view(MobMode::All, false));
    let (rect, shapes) = Fixture::run_hud(&mut handler);
    assert_eq!(rect, Rect::NOTHING);
    assert_eq!(shapes, 0);
}

#[test]
fn a_zero_sized_layer_paints_nothing() {
    let mut handler = MobFrameHandler::new(Fixture::view(MobMode::All, true));
    let (rect, shapes) = Fixture::run(&mut handler, LayerKind::Hud, 0, 0, 1.0);
    assert_eq!(rect, Rect::NOTHING);
    assert_eq!(shapes, 0);
}

#[test]
fn a_zero_pixels_per_point_paints_nothing() {
    let mut handler = MobFrameHandler::new(Fixture::view(MobMode::All, true));
    let (rect, shapes) = Fixture::run(&mut handler, LayerKind::Hud, 800, 600, 0.0);
    assert_eq!(rect, Rect::NOTHING);
    assert_eq!(shapes, 0);
}

#[test]
fn the_float_colours_convert() {
    assert_eq!(MobPainter::color([1.0, 0.549, 0.102, 1.0]), Color32::from_rgb(0xFF, 0x8C, 0x1A));
    assert_eq!(MobPainter::color([0.239, 0.608, 1.0, 1.0]), Color32::from_rgb(0x3D, 0x9B, 0xFF));
}
