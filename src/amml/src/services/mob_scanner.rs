use std::sync::Arc;

use amml_api::{ActorEntry, Area, BlockSource, Client, Ctx, Screen};
use levels_core::services::MobScanPlanner;
use levels_core::structs::info::ActorSample;
use levels_core::structs::mobs::{Mob, MobBounds, MobMode, MobSnapshot, TopScreen};
use levels_core::structs::world::Vec3f;

use crate::services::{ActorConverter, LevelsLog, Overlay};
use crate::types::MobShare;

const _: () = assert!(BlockSource::<'static>::MAX_ACTORS == MobScanPlanner::MAX_ACTORS);

// the game reads of the mob markers on the client tick: it scans the actors when the markers want them and publishes
// the snapshot to the frame thread. Every buffer is made in new()
pub struct MobScanner {
    ctx: Ctx,
    log: LevelsLog,
    share: Arc<MobShare>,
    entries: Box<[ActorEntry; BlockSource::<'static>::MAX_ACTORS]>,
    staged: MobSnapshot,
    last_mode: MobMode,
    actors_warned: bool,
}

impl MobScanner {
    pub fn new(ctx: Ctx, log: LevelsLog, share: Arc<MobShare>) -> Self {
        Self {
            ctx,
            log,
            share,
            entries: Box::new([ActorEntry::default(); BlockSource::<'static>::MAX_ACTORS]),
            staged: MobSnapshot::default(),
            last_mode: MobMode::Off,
            actors_warned: false,
        }
    }

    pub fn tick(&mut self, client: &Client<'_>, overlay: &mut Overlay) {
        self.share.set_active(overlay.mobs().wants_hud_lease());
        let mode = overlay.mobs().mode();
        if mode != self.last_mode {
            self.last_mode = mode;
            self.log.mobs_mode(mode);
        }
        if overlay.mobs_mut().scan_due() {
            self.scan(client, overlay);
        }
        let top_screen = client.top_screen().map(Self::top_screen);
        overlay.mobs().snapshot_into(top_screen, &mut self.staged);
        // a busy share skips this tick; the next tick publishes again
        self.share.publish(&self.staged);
    }

    // the buffers of the scanner
    pub fn resident_bytes(&self) -> u64 {
        let staged = self.staged.mobs.capacity() * std::mem::size_of::<Mob>();
        (std::mem::size_of::<Self>() + std::mem::size_of::<[ActorEntry; BlockSource::<'static>::MAX_ACTORS]>() + staged)
            as u64
    }

    fn scan(&mut self, client: &Client<'_>, overlay: &mut Overlay) {
        if !self.ctx.supports(Area::WORLD_ACTORS_IN.at(2)) {
            if !self.actors_warned {
                self.actors_warned = true;
                self.log.mobs_no_actors();
            }
            overlay.mobs_mut().clear_mobs();
            return;
        }
        let player = client.local_player();
        let Some((centre, region)) = player.as_ref().and_then(|player| player.position().zip(player.block_source()))
        else {
            overlay.mobs_mut().clear_mobs();
            return;
        };
        let centre = Vec3f { x: centre.x, y: centre.y, z: centre.z };
        let entries = &mut self.entries[..];
        let mut query = |bounds: MobBounds, samples: &mut [ActorSample]| {
            let count = region.actors_in_entries(ActorConverter::aabb(bounds.min, bounds.max), entries);
            ActorConverter::fill(&entries[..count], samples);
            count
        };
        overlay.mobs_mut().scan(centre, &mut query);
    }

    // the one place that converts the loader's screen; a screen the mod does not know counts as one that draws
    fn top_screen(screen: Screen) -> TopScreen {
        match screen {
            Screen::Hud => TopScreen::Hud,
            Screen::Pause => TopScreen::Pause,
            Screen::Container => TopScreen::Container,
            Screen::Start => TopScreen::Start,
            Screen::Loading => TopScreen::Loading,
            Screen::Toast => TopScreen::Toast,
            Screen::Other => TopScreen::Other,
            _ => TopScreen::Other,
        }
    }
}
