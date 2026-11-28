use crate::config::MobsConfig;
use crate::services::MobScanPlanner;
use crate::structs::frame::FrameStatus;
use crate::structs::info::ActorSample;
use crate::structs::manager::ManagerSignal;
use crate::structs::mobs::{Mob, MobBounds, MobMode, MobSnapshot, MobViewSettings, TopScreen};
use crate::structs::world::Vec3f;

// The mob markers' mode, world lifecycle and Hud lease state, and the mobs the last scan found.
pub struct MobView {
    config: MobsConfig,
    mode: MobMode,
    planner: MobScanPlanner,
    in_world: bool,
    dimension: i32,
    lease_lost: bool,
    // scan ticks still to skip after a scan that split
    skip_ticks: u8,
}

impl MobView {
    // The screens that cover the markers.
    pub const HIDING_SCREENS: [TopScreen; 4] =
        [TopScreen::Pause, TopScreen::Container, TopScreen::Start, TopScreen::Loading];

    // After a scan that split, a scan is due on every 4th tick; after one that did not, on every tick.
    pub const SPLIT_SCAN_EVERY_TICKS: u8 = 4;

    pub fn new(config: &MobsConfig) -> Self {
        Self {
            config: config.clone(),
            mode: config.mode,
            planner: MobScanPlanner::new(),
            in_world: false,
            dimension: 0,
            lease_lost: false,
            skip_ticks: 0,
        }
    }

    // A changed mode setting applies at once; any other change keeps the mode the key chose.
    pub fn apply_config(&mut self, config: &MobsConfig) {
        if config.mode != self.config.mode {
            self.mode = config.mode;
            self.skip_ticks = 0;
        }
        self.config = config.clone();
    }

    pub fn signal(&mut self, signal: ManagerSignal) {
        match signal {
            ManagerSignal::MobsPressed => {
                self.mode = self.mode.next();
                self.skip_ticks = 0;
            }
            ManagerSignal::HudLeaseLost => self.lease_lost = true,
            ManagerSignal::HudLeaseRestored => self.lease_lost = false,
            ManagerSignal::Disabled => {
                self.mode = MobMode::Off;
                self.lease_lost = false;
            }
            _ => {}
        }
    }

    pub fn frame(&mut self, status: &FrameStatus) {
        if status.in_world && !status.has_player {
            self.clear_mobs();
            return;
        }
        if status.in_world {
            if !self.in_world {
                self.mode = self.config.mode;
                self.skip_ticks = 0;
            } else if self.dimension != status.dimension {
                self.clear_mobs();
            }
            self.dimension = status.dimension;
        } else if self.in_world {
            self.mode = self.config.mode;
            self.clear_mobs();
        }
        self.in_world = status.in_world;
    }

    pub fn mode(&self) -> MobMode {
        self.mode
    }

    pub fn wants_hud_lease(&self) -> bool {
        self.in_world && self.mode != MobMode::Off
    }

    pub fn wants_scan(&self) -> bool {
        self.wants_hud_lease() && !self.lease_lost
    }

    // Whether this tick scans. Call it once per tick: it counts the ticks a split scan skips.
    pub fn scan_due(&mut self) -> bool {
        if !self.wants_scan() {
            return false;
        }
        if self.skip_ticks > 0 {
            self.skip_ticks -= 1;
            return false;
        }
        true
    }

    // The scan could not run: no mobs stay published and the next scan is due at once.
    pub fn clear_mobs(&mut self) {
        self.planner.clear();
        self.skip_ticks = 0;
    }

    pub fn scan<F>(&mut self, centre: Vec3f, query: &mut F)
    where
        F: FnMut(MobBounds, &mut [ActorSample]) -> usize,
    {
        self.planner.scan(centre, self.config.range as f32, self.config.players, query);
        self.skip_ticks = if self.planner.did_split() { Self::SPLIT_SCAN_EVERY_TICKS - 1 } else { 0 };
    }

    pub fn mobs(&self) -> &[Mob] {
        self.planner.mobs()
    }

    pub fn settings(&self) -> MobViewSettings {
        MobViewSettings::from_config(&self.config, self.mode)
    }

    // None, a top screen that cannot be read, counts as visible.
    pub fn is_visible(&self, top_screen: Option<TopScreen>) -> bool {
        self.wants_scan() && !top_screen.is_some_and(|screen| Self::HIDING_SCREENS.contains(&screen))
    }

    pub fn snapshot_into(&self, top_screen: Option<TopScreen>, out: &mut MobSnapshot) {
        out.mobs.clear();
        out.mobs.extend_from_slice(self.planner.mobs());
        out.settings = self.settings();
        out.hostile_color = self.config.hostile_color;
        out.friendly_color = self.config.friendly_color;
        out.visible = self.is_visible(top_screen);
    }

    pub fn resident_bytes(&self) -> u64 {
        std::mem::size_of::<Self>() as u64 + self.planner.resident_bytes()
    }
}
