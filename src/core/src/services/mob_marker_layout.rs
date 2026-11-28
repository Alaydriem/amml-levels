use crate::services::{MobProjector, MobScanPlanner};
use crate::structs::mobs::shown_mob::ShownMob;
use crate::structs::mobs::{
    Mob, MobCamera, MobDrawItem, MobGroup, MobLabelMode, MobMode, MobViewSettings, ScreenPoint, ScreenSize,
};
use crate::structs::world::Vec3f;

// Turns the scanned mobs into the draw items of one frame. Its buffers are made once and reused.
pub struct MobMarkerLayout {
    items: Vec<MobDrawItem>,
    shown: Vec<ShownMob>,
    order: Vec<usize>,
}

impl MobMarkerLayout {
    // The most mobs that get a box or brackets. Farther mobs get a diamond.
    pub const MAX_BOXES: usize = 64;
    // A box that spans fewer points than this on both axes becomes a diamond.
    pub const MIN_BOX: f32 = 8.0;
    // Length of a friendly corner bracket, as a fraction of the edge.
    pub const BRACKET: f32 = 0.25;
    // How near the screen center a mob must be to count as aimed, as a fraction of the width.
    pub const AIM_RADIUS: f32 = 0.1;
    // How far inside the screen edge an arrow sits, in points.
    pub const EDGE_MARGIN: f32 = 24.0;
    // The most mobs one layout reads; the scan never gives more.
    pub const MAX_SHOWN: usize = MobScanPlanner::MAX_MOBS;
    // The most arrows one layout gives, whatever the setting says.
    pub const MAX_ARROWS: usize = 32;
    // The most labels one layout gives, whatever the setting says.
    pub const MAX_LABELS: usize = 32;
    // The most lines one boxed mob gives: a friendly mob has two brackets on each of 12 edges.
    pub const LINES_PER_BOX: usize = 24;
    // The most draw items one layout gives.
    pub const MAX_ITEMS: usize =
        Self::MAX_BOXES * Self::LINES_PER_BOX + Self::MAX_SHOWN + Self::MAX_ARROWS + Self::MAX_LABELS;

    // Corner index pairs of the 12 box edges (corner bit 0 is x, bit 1 is y, bit 2 is z).
    const EDGES: [(usize, usize); 12] =
        [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)];

    pub fn new() -> Self {
        Self {
            items: Vec::with_capacity(Self::MAX_ITEMS),
            shown: Vec::with_capacity(Self::MAX_SHOWN),
            order: Vec::with_capacity(Self::MAX_SHOWN),
        }
    }

    // Capacity of the draw item buffer; it stays the same for the life of the layout.
    pub fn item_capacity(&self) -> usize {
        self.items.capacity()
    }

    pub fn build(
        &mut self,
        mobs: &[Mob],
        camera: Option<&MobCamera>,
        screen: ScreenSize,
        settings: &MobViewSettings,
    ) -> &[MobDrawItem] {
        self.items.clear();
        self.shown.clear();
        self.order.clear();
        if settings.mode != MobMode::Off
            && let Some(camera) = camera
        {
            self.markers(mobs, camera, screen, settings);
        }
        &self.items
    }

    fn markers(&mut self, mobs: &[Mob], camera: &MobCamera, screen: ScreenSize, settings: &MobViewSettings) {
        for (index, mob) in mobs.iter().enumerate() {
            if self.shown.len() >= Self::MAX_SHOWN {
                break;
            }
            if !settings.mode.shows(mob.group) {
                continue;
            }
            let centre = mob.bounds.centre();
            let on_screen = MobProjector::project(camera, screen, centre)
                .filter(|s| s.x >= 0.0 && s.x <= screen.width && s.y >= 0.0 && s.y <= screen.height);
            self.shown.push(ShownMob { index, centre, distance: camera.position.distance(centre), on_screen });
        }

        // On-screen mobs rank first, then off-screen ones, each by distance. A mob uses one of the
        // MAX_BOXES slots only when it gives an item; once the slots are gone, an on-screen mob gets
        // a diamond and an off-screen mob gets nothing.
        self.order.extend(0..self.shown.len());
        self.sort_order(true);
        let mut slots = 0;
        for k in 0..self.order.len() {
            let s = self.shown[self.order[k]];
            let mob = &mobs[s.index];
            if slots < Self::MAX_BOXES {
                let before = self.items.len();
                self.draw_box(&s, mob, camera, screen);
                if self.items.len() > before {
                    slots += 1;
                }
            } else if let Some(at) = s.on_screen {
                self.items.push(MobDrawItem::Diamond { at, group: mob.group });
            }
        }
        if settings.edge_arrows {
            self.arrows(mobs, camera, screen, settings.max_arrows.min(Self::MAX_ARROWS));
        }
        self.labels(mobs, camera, screen, settings);
    }

    // Sorts the indices in `order` by distance, nearest first; equal distances keep list order.
    // With `on_screen_first`, the mobs with a center on screen come before the others.
    fn sort_order(&mut self, on_screen_first: bool) {
        let shown = &self.shown;
        self.order.sort_unstable_by(|&a, &b| {
            let (sa, sb) = (&shown[a], &shown[b]);
            let rank = |s: &ShownMob| on_screen_first && s.on_screen.is_none();
            rank(sa).cmp(&rank(sb)).then_with(|| sa.distance.total_cmp(&sb.distance)).then_with(|| a.cmp(&b))
        });
    }

    fn draw_box(&mut self, s: &ShownMob, mob: &Mob, camera: &MobCamera, screen: ScreenSize) {
        let group = mob.group;
        let corners = mob.bounds.corners();
        let (mut min_x, mut max_x) = (f32::INFINITY, f32::NEG_INFINITY);
        let (mut min_y, mut max_y) = (f32::INFINITY, f32::NEG_INFINITY);
        let mut projected = 0;
        for &c in &corners {
            if let Some(p) = MobProjector::project(camera, screen, c) {
                projected += 1;
                min_x = min_x.min(p.x);
                max_x = max_x.max(p.x);
                min_y = min_y.min(p.y);
                max_y = max_y.max(p.y);
            }
        }
        if projected == corners.len() && max_x - min_x < Self::MIN_BOX && max_y - min_y < Self::MIN_BOX {
            if let Some(at) = s.on_screen {
                self.items.push(MobDrawItem::Diamond { at, group });
            }
            return;
        }
        for (i, j) in Self::EDGES {
            let (a, b) = (corners[i], corners[j]);
            match group {
                MobGroup::Hostile => self.push_line(camera, screen, a, b, group),
                MobGroup::Friendly => {
                    self.push_line(camera, screen, a, Self::lerp(a, b, Self::BRACKET), group);
                    self.push_line(camera, screen, b, Self::lerp(b, a, Self::BRACKET), group);
                }
            }
        }
    }

    fn push_line(&mut self, camera: &MobCamera, screen: ScreenSize, a: Vec3f, b: Vec3f, group: MobGroup) {
        if let Some((a, b)) = MobProjector::clip_segment(camera, screen, a, b) {
            self.items.push(MobDrawItem::Line { a, b, group });
        }
    }

    fn lerp(a: Vec3f, b: Vec3f, t: f32) -> Vec3f {
        Vec3f { x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t, z: a.z + (b.z - a.z) * t }
    }

    fn arrows(&mut self, mobs: &[Mob], camera: &MobCamera, screen: ScreenSize, max: usize) {
        self.order.clear();
        self.order.extend((0..self.shown.len()).filter(|&i| self.shown[i].on_screen.is_none()));
        self.sort_order(false);
        for k in 0..self.order.len().min(max) {
            let s = self.shown[self.order[k]];
            let (nx, ny) = MobProjector::direction(camera, s.centre);
            // NDC to screen proportions, then a unit vector again.
            let (dx, dy) = (nx * screen.width, ny * screen.height);
            let len = (dx * dx + dy * dy).sqrt();
            let (dx, dy) = if len < f32::EPSILON { (0.0, -1.0) } else { (dx / len, dy / len) };
            let half_w = (screen.width / 2.0 - Self::EDGE_MARGIN).max(0.0);
            let half_h = (screen.height / 2.0 - Self::EDGE_MARGIN).max(0.0);
            let tx = if dx.abs() > f32::EPSILON { half_w / dx.abs() } else { f32::INFINITY };
            let ty = if dy.abs() > f32::EPSILON { half_h / dy.abs() } else { f32::INFINITY };
            let t = tx.min(ty);
            let at = ScreenPoint { x: screen.width / 2.0 + dx * t, y: screen.height / 2.0 + dy * t };
            self.items.push(MobDrawItem::Arrow { at, dir: (dx, dy), group: mobs[s.index].group });
        }
    }

    fn labels(&mut self, mobs: &[Mob], camera: &MobCamera, screen: ScreenSize, settings: &MobViewSettings) {
        match settings.labels {
            MobLabelMode::None => {}
            MobLabelMode::Aimed => {
                let (cx, cy) = (screen.width / 2.0, screen.height / 2.0);
                let mut best: Option<(usize, f32)> = None;
                for (i, s) in self.shown.iter().enumerate() {
                    if let Some(p) = s.on_screen {
                        let d = ((p.x - cx).powi(2) + (p.y - cy).powi(2)).sqrt();
                        if best.is_none_or(|(_, bd)| d < bd) {
                            best = Some((i, d));
                        }
                    }
                }
                if let Some((i, d)) = best
                    && d <= Self::AIM_RADIUS * screen.width
                {
                    self.push_label(i, mobs, camera, screen);
                }
            }
            MobLabelMode::Near => {
                self.order.clear();
                self.order.extend(
                    (0..self.shown.len()).filter(|&i| {
                        self.shown[i].on_screen.is_some() && self.shown[i].distance <= settings.label_range
                    }),
                );
                self.sort_order(false);
                for k in 0..self.order.len().min(settings.max_labels.min(Self::MAX_LABELS)) {
                    self.push_label(self.order[k], mobs, camera, screen);
                }
            }
        }
    }

    fn push_label(&mut self, i: usize, mobs: &[Mob], camera: &MobCamera, screen: ScreenSize) {
        let s = self.shown[i];
        let mob = &mobs[s.index];
        let top = Vec3f { x: s.centre.x, y: mob.bounds.max.y, z: s.centre.z };
        // The top centre is in front of the camera when the centre is; fall back to the centre.
        if let Some(at) = MobProjector::project(camera, screen, top).or(s.on_screen) {
            self.items.push(MobDrawItem::Label { at, actor_type: mob.actor_type, distance: s.distance });
        }
    }
}

impl Default for MobMarkerLayout {
    fn default() -> Self {
        Self::new()
    }
}
