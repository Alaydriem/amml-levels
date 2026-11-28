use egui::epaint::PathShape;
use egui::{Align2, Color32, CornerRadius, FontId, Painter as EguiPainter, Pos2, Shape, Stroke, Vec2, pos2, vec2};
use levels_core::services::MobNames;
use levels_core::structs::mobs::{MobDrawItem, MobGroup, ScreenPoint};

// Draws the mob draw list with an egui painter.
pub struct MobPainter;

impl MobPainter {
    // half the width of a diamond, in points
    const DIAMOND_HALF: f32 = 5.0;
    // length of an arrow, in points
    const ARROW_LEN: f32 = 12.0;
    // space between the top of a box and its label, in points
    const LABEL_GAP: f32 = 4.0;
    const TEXT_SIZE: f32 = 13.0;
    const PAD: f32 = 4.0;

    // A float RGBA colour as an egui colour.
    pub fn color(rgba: [f32; 4]) -> Color32 {
        let [r, g, b, a] = rgba.map(|c| (c * 255.0).round() as u8);
        Color32::from_rgba_unmultiplied(r, g, b, a)
    }

    // `text` is the buffer the label text is made in; the caller keeps it between frames.
    pub fn paint(painter: &EguiPainter, items: &[MobDrawItem], hostile: Color32, friendly: Color32, text: &mut String) {
        let colour = |group: MobGroup| if group == MobGroup::Hostile { hostile } else { friendly };
        for item in items {
            match item {
                MobDrawItem::Line { a, b, group } => Self::line(painter, *a, *b, colour(*group)),
                MobDrawItem::Diamond { at, group } => Self::diamond(painter, *at, *group, colour(*group)),
                MobDrawItem::Label { at, actor_type, distance } => {
                    MobNames::label(*actor_type, *distance, text);
                    Self::label(painter, *at, text);
                }
                MobDrawItem::Arrow { at, dir, group } => Self::arrow(painter, *at, *dir, *group, colour(*group)),
            }
        }
    }

    fn outline() -> Color32 {
        Color32::from_black_alpha(160)
    }

    fn pos(p: ScreenPoint) -> Pos2 {
        pos2(p.x, p.y)
    }

    fn line(painter: &EguiPainter, a: ScreenPoint, b: ScreenPoint, colour: Color32) {
        let points = [Self::pos(a), Self::pos(b)];
        painter.line_segment(points, Stroke::new(4.0, Self::outline()));
        painter.line_segment(points, Stroke::new(2.0, colour));
    }

    // Hostile shapes are filled; friendly shapes are stroke only
    fn shape(painter: &EguiPainter, points: Vec<Pos2>, group: MobGroup, colour: Color32) {
        if group == MobGroup::Hostile {
            painter.add(Shape::Path(PathShape::convex_polygon(points, colour, Stroke::new(1.0, Self::outline()))));
        } else {
            painter.add(Shape::closed_line(points.clone(), Stroke::new(4.0, Self::outline())));
            painter.add(Shape::closed_line(points, Stroke::new(2.0, colour)));
        }
    }

    fn diamond(painter: &EguiPainter, at: ScreenPoint, group: MobGroup, colour: Color32) {
        let (c, h) = (Self::pos(at), Self::DIAMOND_HALF);
        let points = vec![c + vec2(0.0, -h), c + vec2(h, 0.0), c + vec2(0.0, h), c + vec2(-h, 0.0)];
        Self::shape(painter, points, group, colour);
    }

    fn arrow(painter: &EguiPainter, at: ScreenPoint, dir: (f32, f32), group: MobGroup, colour: Color32) {
        let d = Vec2::new(dir.0, dir.1);
        let d = if d.length() > f32::EPSILON { d.normalized() } else { vec2(0.0, -1.0) };
        let side = vec2(-d.y, d.x);
        let tip = Self::pos(at) + d * (Self::ARROW_LEN * 0.5);
        let base = Self::pos(at) - d * (Self::ARROW_LEN * 0.5);
        let points = vec![tip, base + side * (Self::ARROW_LEN * 0.4), base - side * (Self::ARROW_LEN * 0.4)];
        Self::shape(painter, points, group, colour);
    }

    // `at` is the top centre of the box: the label sits a few points above it, anchored by its bottom edge
    fn label(painter: &EguiPainter, at: ScreenPoint, text: &str) {
        Self::text_box_at(painter, Align2::CENTER_BOTTOM, pos2(at.x, at.y - Self::LABEL_GAP), text, Self::TEXT_SIZE);
    }

    // White text on a dark rounded background
    fn text_box_at(painter: &EguiPainter, anchor: Align2, pos: Pos2, text: &str, size: f32) {
        let galley = painter.layout_no_wrap(text.to_string(), FontId::proportional(size), Color32::WHITE);
        let outer = anchor.anchor_size(pos, galley.size() + Vec2::splat(Self::PAD * 2.0));
        painter.rect_filled(outer, CornerRadius::same(3), Color32::from_black_alpha(170));
        painter.galley(outer.min + Vec2::splat(Self::PAD), galley, Color32::WHITE);
    }
}
