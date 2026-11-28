use std::sync::Arc;

use amm_client::link::{FrameHandler, FrameInputView, FrameReply};
use amm_core::structs::frame::{CursorShape, LayerKind};
use egui::{Context, Id, LayerId, Order, Pos2, Rect, vec2};
use levels_core::services::MobMarkerLayout;
use levels_core::structs::mobs::{MobCamera, MobMode, MobSnapshot, ScreenSize};

use super::MobPainter;
use crate::types::MobShare;

// Paints the mob markers in the Hud layer of the mod manager.
pub struct MobFrameHandler {
    share: Arc<MobShare>,
    layout: MobMarkerLayout,
    // the last copy of the share; a busy share leaves it as it was, so the markers do not blink
    snapshot: MobSnapshot,
    camera: Option<MobCamera>,
    text: String,
}

impl MobFrameHandler {
    pub fn new(share: Arc<MobShare>) -> Self {
        Self {
            share,
            layout: MobMarkerLayout::new(),
            snapshot: MobSnapshot::default(),
            camera: None,
            text: String::with_capacity(64),
        }
    }

    // One pass of `layer`. Only the Hud layer paints; the answer is the area it painted in, or `Rect::NOTHING`.
    #[doc(hidden)]
    pub fn paint_layer(
        &mut self,
        ctx: &Context,
        layer: LayerKind,
        width: u32,
        height: u32,
        pixels_per_point: f32,
    ) -> Rect {
        match layer {
            LayerKind::Hud => self.paint_hud(ctx, width, height, pixels_per_point),
            LayerKind::Overlay => Rect::NOTHING,
        }
    }

    fn paint_hud(&mut self, ctx: &Context, width: u32, height: u32, pixels_per_point: f32) -> Rect {
        // a busy share keeps the last copy
        self.share.copy_into(&mut self.snapshot);
        self.share.copy_camera_into(&mut self.camera);
        if !self.snapshot.visible || self.snapshot.settings.mode == MobMode::Off {
            return Rect::NOTHING;
        }
        if !pixels_per_point.is_finite() || pixels_per_point <= 0.0 {
            return Rect::NOTHING;
        }
        let size = ScreenSize { width: width as f32 / pixels_per_point, height: height as f32 / pixels_per_point };
        if size.width <= 0.0 || size.height <= 0.0 {
            return Rect::NOTHING;
        }
        let items = self.layout.build(&self.snapshot.mobs, self.camera.as_ref(), size, &self.snapshot.settings);
        if items.is_empty() {
            return Rect::NOTHING;
        }
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(size.width, size.height));
        let layer = LayerId::new(Order::Foreground, Id::unique("levels_mobs"));
        let painter = ctx.layer_painter(layer).with_clip_rect(screen);
        let hostile = MobPainter::color(self.snapshot.hostile_color);
        let friendly = MobPainter::color(self.snapshot.friendly_color);
        MobPainter::paint(&painter, items, hostile, friendly, &mut self.text);
        screen
    }
}

impl FrameHandler for MobFrameHandler {
    fn frame(&mut self, ctx: &Context, input: &FrameInputView) -> FrameReply {
        let data = input.data();
        let layer_rect = self.paint_layer(ctx, input.layer(), data.width, data.height, data.pixels_per_point);
        FrameReply { cursor: CursorShape::Default, layer_rect }
    }
}
