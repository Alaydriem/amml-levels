use amml_api::Logger;
use levels_core::structs::biome::BiomeLines;
use levels_core::structs::info::InfoMode;
use levels_core::structs::mobs::MobMode;

use crate::types::WorldSlot;

// the proof lines of the mod: each message starts with `levels: ` and the changing parts are fields
#[derive(Clone, Copy)]
pub struct LevelsLog {
    log: Logger,
}

impl LevelsLog {
    pub fn new(log: Logger) -> Self {
        Self { log }
    }

    pub fn manager_linked(&self) {
        self.log.info("levels: manager linked", &[]);
    }

    pub fn manager_missing(&self) {
        self.log.error("levels: manager missing, overlay off", &[]);
    }

    pub fn dimension_unreadable(&self) {
        self.log.warn("levels: dimension unreadable", &[]);
    }

    pub fn graphics_mode(&self, vibrant: bool) {
        self.log.info("levels: graphics mode seen", &[("vibrant", if vibrant { "1" } else { "0" })]);
    }

    pub fn lease_held(&self) {
        self.log.info("levels: world draw lease held", &[]);
    }

    pub fn lease_released(&self) {
        self.log.info("levels: world draw lease released", &[]);
    }

    pub fn scan(&self, columns: usize, surfaces: usize) {
        self.log.info("levels: scan", &[("columns", &columns.to_string()), ("surfaces", &surfaces.to_string())]);
    }

    pub fn mesh_built(&self, slot: WorldSlot, quads: usize) {
        self.log.info("levels: mesh built", &[("slot", slot.as_str()), ("quads", &quads.to_string())]);
    }

    pub fn meshes_stale(&self, slot: WorldSlot) {
        self.log.info("levels: meshes stale, rebuilt", &[("slot", slot.as_str())]);
    }

    pub fn build_failed(&self, slot: WorldSlot, error: &str, tries: u32) {
        self.log.warn(
            "levels: mesh build failed",
            &[("slot", slot.as_str()), ("error", error), ("tries", &tries.to_string())],
        );
    }

    pub fn build_given_up(&self, slot: WorldSlot) {
        self.log.error(
            "levels: mesh build failed again, slot stays empty until its quads change",
            &[("slot", slot.as_str())],
        );
    }

    pub fn draw_refused(&self, slot: WorldSlot, error: &str) {
        self.log.warn("levels: mesh draw refused", &[("slot", slot.as_str()), ("error", error)]);
    }

    pub fn world_drawn(&self, meshes: u32, vibrant: bool) {
        self.log.info(
            "levels: world drawn",
            &[("meshes", &meshes.to_string()), ("vibrant", if vibrant { "1" } else { "0" })],
        );
    }

    pub fn sphere_dropped(&self, count: usize) {
        self.log.info("levels: sphere dropped", &[("count", &count.to_string())]);
    }

    pub fn sphere_removed(&self, count: usize) {
        self.log.info("levels: sphere removed", &[("count", &count.to_string())]);
    }

    pub fn spheres_cleared(&self) {
        self.log.info("levels: spheres cleared", &[]);
    }

    pub fn info_shown(&self, mode: InfoMode) {
        let mode = match mode {
            InfoMode::Toggle => "toggle",
            InfoMode::Hold => "hold",
        };
        self.log.info("levels: info shown", &[("mode", mode)]);
    }

    pub fn info_hidden(&self) {
        self.log.info("levels: info hidden", &[]);
    }

    pub fn biome_highlight(&self, biome: &str, lines: BiomeLines) {
        let lines = match lines {
            BiomeLines::Flat => "flat",
            BiomeLines::Grid => "grid",
        };
        self.log.info("levels: biome highlight", &[("biome", biome), ("lines", lines)]);
    }

    pub fn biome_highlight_off(&self) {
        self.log.info("levels: biome highlight off", &[]);
    }

    pub fn biome_highlight_unavailable(&self) {
        self.log.warn("levels: biome highlight not available", &[]);
    }

    pub fn biome_highlight_refused(&self, error: &str) {
        self.log.warn("levels: biome highlight refused", &[("error", error)]);
    }

    pub fn mobs_mode(&self, mode: MobMode) {
        self.log.info("levels: mob markers", &[("mode", mode.as_str())]);
    }

    pub fn mobs_no_actors(&self) {
        self.log.warn("levels: mob markers off, actors not served", &[]);
    }

    pub fn mobs_no_camera(&self) {
        self.log.warn("levels: mob markers have no camera", &[]);
    }

    pub fn info_entities(&self, total: u16, hostile: u16, passive: u16) {
        self.log.info(
            "levels: info entities",
            &[("total", &total.to_string()), ("hostile", &hostile.to_string()), ("passive", &passive.to_string())],
        );
    }
}
