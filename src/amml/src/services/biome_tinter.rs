use amml_api::{ApiError, BiomeTintSpec, Ctx, TintLines};
use levels_core::structs::biome::{BiomeHighlight, BiomeLines};

use crate::services::LevelsLog;

// tells the loader which biome to tint. The loader is called only when what core wants differs from what it last
// accepted
pub struct BiomeTinter {
    ctx: Ctx,
    log: LevelsLog,
    accepted: Option<BiomeHighlight>,
    // what the loader last refused; it is not asked again until core wants something else
    refused: Option<Option<BiomeHighlight>>,
    // false once the loader has said that it does not serve the tint
    is_available: bool,
}

impl BiomeTinter {
    const NAMESPACE: &'static str = "minecraft";

    pub fn new(ctx: Ctx, log: LevelsLog) -> Self {
        Self { ctx, log, accepted: None, refused: None, is_available: true }
    }

    pub fn tick(&mut self, wanted: Option<BiomeHighlight>) {
        if !self.is_available {
            return;
        }
        if wanted == self.accepted {
            self.refused = None;
            return;
        }
        if self.refused == Some(wanted) {
            return;
        }
        let biome = wanted.map(|highlight| format!("{}:{}", Self::NAMESPACE, highlight.name));
        let spec = wanted.zip(biome.as_deref()).map(|(highlight, biome)| BiomeTintSpec {
            biome,
            color: highlight.color,
            line_color: highlight.line_color,
            lines: match highlight.lines {
                BiomeLines::Flat => TintLines::Flat,
                BiomeLines::Grid => TintLines::Grid,
            },
        });
        match self.ctx.biome_tint().set(spec) {
            Ok(()) => {
                self.accepted = wanted;
                self.refused = None;
                match wanted.zip(biome.as_deref()) {
                    Some((highlight, biome)) => self.log.biome_highlight(biome, highlight.lines),
                    None => self.log.biome_highlight_off(),
                }
            }
            // before the first frame; the next tick asks again
            Err(ApiError::NotReady) => {}
            Err(ApiError::NotAvailable) => {
                self.is_available = false;
                self.log.biome_highlight_unavailable();
            }
            Err(error) => {
                self.refused = Some(wanted);
                self.log.biome_highlight_refused(&error.to_string());
            }
        }
    }
}
