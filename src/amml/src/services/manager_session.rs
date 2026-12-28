use amm_client::control::ControlId;
use amm_client::link::{EventDrain, LinkState, ManagerLink};
use amm_core::errors::LinkError;
use amm_core::structs::descriptor::Capability;
use amm_core::structs::event::{KeybindPhase, ModEvent};
use amm_core::structs::lease::AcquireOutcome;
use amml_api::Ctx;
use levels_core::config::LevelsConfig;
use levels_core::services::LevelsController;
use levels_core::structs::biome::BiomeKeyAction;
use levels_core::structs::manager::ManagerSignal;

use crate::services::{DeckControls, LevelsLog, MobFrameHandler};
use crate::types::LeaseState;

// the registration with the mod manager: turns its events into signals for core, keeps the WorldDraw lease while the
// overlay or a marker needs the world draw and the Hud lease while core wants the info panel or the mob markers
pub struct ManagerSession {
    link: ManagerLink,
    // events of one poll, at most one drain buffer, sized once in connect
    pending: Vec<ModEvent>,
    lease: LeaseState,
    hud_lease: LeaseState,
    // a key press was refused and the sound is still owed
    is_refused: bool,
    controls: DeckControls,
    log: LevelsLog,
}

impl ManagerSession {
    pub const DESCRIPTOR: &'static str = include_str!("../../descriptor.hcl");

    // the indexes of the keybinds in the descriptor
    pub(crate) const TOGGLE_ACTION: u16 = 0;
    pub(crate) const BORDERS_ACTION: u16 = 1;
    pub(crate) const SPHERE_DROP_ACTION: u16 = 2;
    pub(crate) const SPHERE_REMOVE_ACTION: u16 = 3;
    pub(crate) const SPHERE_CLEAR_ACTION: u16 = 4;
    pub(crate) const INFO_ACTION: u16 = 5;
    pub(crate) const MOBS_ACTION: u16 = 6;
    const BIOME_ACTION: u16 = 7;
    // the saved value the biome key changes
    const HIGHLIGHT_PATH: &'static str = "biome.highlight";

    // the link waits for the manager's tables; `state` says when it is connected
    pub fn start(ctx: &Ctx, handler: MobFrameHandler) -> Result<Self, LinkError> {
        let link = ManagerLink::start(ctx, Self::DESCRIPTOR, Some(handler))?;
        Ok(Self {
            link,
            pending: Vec::with_capacity(EventDrain::CAPACITY),
            lease: LeaseState::Released,
            hud_lease: LeaseState::Released,
            is_refused: false,
            controls: DeckControls::new(),
            log: LevelsLog::new(ctx.log()),
        })
    }

    pub fn state(&self) -> LinkState {
        self.link.state()
    }

    // true once every mod has loaded and none was the manager
    pub fn manager_missing(&self) -> bool {
        matches!(self.link.config::<LevelsConfig>(), Err(LinkError::NoManager))
    }

    // the manager's checked config.hcl; None, with a warning, when it cannot be read
    pub fn config(&self) -> Option<LevelsConfig> {
        match self.link.config::<LevelsConfig>() {
            Ok(config) => Some(config),
            Err(error) => {
                curia::warn!("config not read", { error: error.to_string() });
                None
            }
        }
    }

    pub fn drain(&mut self, controller: &mut LevelsController) {
        self.pending.clear();
        self.pending.extend(self.link.events());
        for position in 0..self.pending.len() {
            let event = self.pending[position];
            self.handle(event, controller);
        }
    }

    // brings the deck keys up to date with core; only what changed is sent
    pub fn sync_controls(&mut self, controller: &LevelsController) {
        self.controls.sync(&self.link, controller);
    }

    // whether a key press was refused since the last call
    pub fn take_refusal(&mut self) -> bool {
        std::mem::take(&mut self.is_refused)
    }

    pub fn sync_lease(&mut self, controller: &mut LevelsController) {
        self.sync_world_draw(controller);
        self.sync_hud(controller);
    }

    // keeps the lease while the controller wants a world draw, suspended or not, so the manager can resume it. A lost
    // lease is not asked for again while core hides for it; once core stops hiding (a world leave), it counts as
    // released, so the next wanted world draw acquires before anything draws
    fn sync_world_draw(&mut self, controller: &mut LevelsController) {
        if self.lease == LeaseState::Lost && !controller.is_lease_hidden() {
            self.lease = LeaseState::Released;
        }
        if controller.wants_world_draw() {
            if self.lease == LeaseState::Released {
                self.acquire(controller);
            }
            return;
        }
        if matches!(self.lease, LeaseState::Held | LeaseState::Suspended) {
            self.link.release(Capability::WorldDraw);
            self.lease = LeaseState::Released;
            self.log.lease_released();
        }
    }

    fn acquire(&mut self, controller: &mut LevelsController) {
        match self.link.acquire(Capability::WorldDraw) {
            Ok(AcquireOutcome::Granted | AcquireOutcome::Preempted) => {
                self.lease = LeaseState::Held;
                self.log.lease_held();
                controller.signal(ManagerSignal::LeaseRestored);
            }
            Ok(AcquireOutcome::Denied { .. }) => {
                curia::info!("world draw lease denied");
                self.lease = LeaseState::Lost;
                controller.signal(ManagerSignal::LeaseLost);
            }
            Err(error) => {
                curia::warn!("world draw lease request failed", { error: error.to_string() });
                self.lease = LeaseState::Lost;
                controller.signal(ManagerSignal::LeaseLost);
            }
        }
    }

    // the panel and the markers share one Hud lease: it is wanted while either needs it
    fn wants_hud(controller: &LevelsController) -> bool {
        controller.info().wants_hud_lease() || controller.mobs().wants_hud_lease()
    }

    // keeps the Hud lease while core wants the info panel or the mob markers, suspended or not, so the manager can
    // resume it. A lost lease is not asked for again while either is wanted; once neither is, the lease counts as
    // released, so the next show asks again and a grant brings them back
    fn sync_hud(&mut self, controller: &mut LevelsController) {
        if Self::wants_hud(controller) {
            if self.hud_lease == LeaseState::Released {
                self.acquire_hud(controller);
            }
            return;
        }
        match self.hud_lease {
            LeaseState::Held | LeaseState::Suspended => {
                self.link.release(Capability::Hud);
                self.hud_lease = LeaseState::Released;
            }
            LeaseState::Lost => self.hud_lease = LeaseState::Released,
            LeaseState::Released => {}
        }
    }

    // a preempted grant is a lease the mod now holds, taken from the mod that held it
    fn acquire_hud(&mut self, controller: &mut LevelsController) {
        match self.link.acquire(Capability::Hud) {
            Ok(AcquireOutcome::Granted | AcquireOutcome::Preempted) => {
                self.hud_lease = LeaseState::Held;
                controller.signal(ManagerSignal::HudLeaseRestored);
            }
            Ok(AcquireOutcome::Denied { .. }) => {
                curia::info!("hud lease denied");
                self.hud_lease = LeaseState::Lost;
                controller.signal(ManagerSignal::HudLeaseLost);
            }
            Err(error) => {
                curia::warn!("hud lease request failed", { error: error.to_string() });
                self.hud_lease = LeaseState::Lost;
                controller.signal(ManagerSignal::HudLeaseLost);
            }
        }
    }

    // a revoked lease and the leases of a disabled mod are already gone
    fn handle(&mut self, event: ModEvent, controller: &mut LevelsController) {
        match event {
            ModEvent::Keybind { action, phase: KeybindPhase::Pressed } => self.key_press(action, controller),
            ModEvent::Control { control, step } => self.deck_press(ControlId(control), step, controller),
            ModEvent::Keybind { action: Self::INFO_ACTION, phase: KeybindPhase::Released } => {
                controller.signal(ManagerSignal::InfoReleased);
            }
            // a Hud lease the mod has given back: a suspend or grant for it is stale
            ModEvent::Suspended { capability: Capability::Hud, .. }
            | ModEvent::Granted(Capability::Hud)
            | ModEvent::Resumed(Capability::Hud)
                if self.hud_lease == LeaseState::Released => {}
            ModEvent::Suspended { capability: Capability::Hud, .. } => {
                self.hud_lease = LeaseState::Suspended;
                controller.signal(ManagerSignal::HudLeaseLost);
            }
            ModEvent::Granted(Capability::Hud) | ModEvent::Resumed(Capability::Hud) => {
                self.hud_lease = LeaseState::Held;
                controller.signal(ManagerSignal::HudLeaseRestored);
            }
            ModEvent::Revoked { capability: Capability::Hud, .. } => {
                self.hud_lease = LeaseState::Lost;
                controller.signal(ManagerSignal::HudLeaseLost);
            }
            ModEvent::CapabilityAvailable(Capability::Hud) => {
                if self.hud_lease != LeaseState::Lost {
                    return;
                }
                if Self::wants_hud(controller) {
                    self.acquire_hud(controller);
                } else {
                    self.hud_lease = LeaseState::Released;
                    controller.signal(ManagerSignal::HudLeaseRestored);
                }
            }
            ModEvent::Suspended { capability: Capability::WorldDraw, .. } => {
                self.lease = LeaseState::Suspended;
                controller.signal(ManagerSignal::LeaseSuspended);
            }
            ModEvent::Resumed(Capability::WorldDraw) => {
                self.lease = LeaseState::Held;
                controller.signal(ManagerSignal::LeaseRestored);
            }
            ModEvent::Revoked { capability: Capability::WorldDraw, .. } => {
                self.lease = LeaseState::Lost;
                controller.signal(ManagerSignal::LeaseLost);
            }
            ModEvent::CapabilityAvailable(Capability::WorldDraw) => {
                if self.lease != LeaseState::Lost {
                    return;
                }
                if controller.wants_world_draw() {
                    self.acquire(controller);
                } else {
                    self.lease = LeaseState::Released;
                    controller.signal(ManagerSignal::LeaseRestored);
                }
            }
            ModEvent::Disabled | ModEvent::ManagerGone => {
                self.lease = LeaseState::Released;
                self.hud_lease = LeaseState::Released;
                controller.signal(ManagerSignal::Disabled);
            }
            // only the biome highlight comes back by itself; the lease and the keys bring the rest back
            ModEvent::Enabled => controller.signal(ManagerSignal::Enabled),
            ModEvent::SettingsChanged { .. } => {
                if let Some(config) = self.config() {
                    controller.apply_config(config);
                }
            }
            _ => {}
        }
    }

    fn key_press(&mut self, action: u16, controller: &mut LevelsController) {
        if let Some(signal) = Self::signal_for_action(action) {
            self.apply_key(signal, controller);
        }
    }

    // what a keybind press and a deck press both do with the signal of their key
    fn apply_key(&mut self, signal: ManagerSignal, controller: &mut LevelsController) {
        let before = controller.marker_count();
        controller.signal(signal);
        self.log_spheres(signal, before, controller.marker_count());
        if let Some(action) = controller.take_biome_action() {
            self.biome_key(action, controller);
        }
    }

    // a deck key does what the keybind of its id does. No deck key of this mod is a dial, so a press with a step is
    // ignored
    fn deck_press(&mut self, control: ControlId, step: i8, controller: &mut LevelsController) {
        let action = self.controls.action(control).filter(|_| step == 0);
        if let Some(signal) = action.and_then(Self::signal_for_action) {
            self.apply_key(controller.deck_signal(signal), controller);
        }
    }

    // the manager sends no `SettingsChanged` to the mod that saves a value, so core is told after a good save
    fn biome_key(&mut self, action: BiomeKeyAction, controller: &mut LevelsController) {
        match action {
            BiomeKeyAction::Turn(is_on) => match self.link.set_setting(Self::HIGHLIGHT_PATH, &is_on.into()) {
                Ok(()) => controller.biome_saved(is_on),
                Err(error) => curia::warn!("biome highlight not saved", { error: error.to_string() }),
            },
            BiomeKeyAction::Refuse => {
                curia::info!("biome highlight key refused: no target biome");
                self.is_refused = true;
            }
        }
    }

    // one line for a sphere key that changed the spheres
    fn log_spheres(&self, signal: ManagerSignal, before: usize, after: usize) {
        match signal {
            ManagerSignal::SphereDropPressed if after > before => self.log.sphere_dropped(after),
            ManagerSignal::SphereRemovePressed if after < before => self.log.sphere_removed(after),
            ManagerSignal::SphereClearPressed if before > 0 && after == 0 => self.log.spheres_cleared(),
            _ => {}
        }
    }

    fn signal_for_action(action: u16) -> Option<ManagerSignal> {
        match action {
            Self::TOGGLE_ACTION => Some(ManagerSignal::TogglePressed),
            Self::BORDERS_ACTION => Some(ManagerSignal::BordersPressed),
            Self::SPHERE_DROP_ACTION => Some(ManagerSignal::SphereDropPressed),
            Self::SPHERE_REMOVE_ACTION => Some(ManagerSignal::SphereRemovePressed),
            Self::SPHERE_CLEAR_ACTION => Some(ManagerSignal::SphereClearPressed),
            Self::INFO_ACTION => Some(ManagerSignal::InfoPressed),
            Self::MOBS_ACTION => Some(ManagerSignal::MobsPressed),
            Self::BIOME_ACTION => Some(ManagerSignal::BiomePressed),
            _ => None,
        }
    }
}

impl Drop for ManagerSession {
    // the leases go back before the link closes
    fn drop(&mut self) {
        if matches!(self.hud_lease, LeaseState::Held | LeaseState::Suspended) {
            self.link.release(Capability::Hud);
        }
        if matches!(self.lease, LeaseState::Held | LeaseState::Suspended) {
            self.link.release(Capability::WorldDraw);
            self.log.lease_released();
        }
    }
}
