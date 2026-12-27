use crate::config::BiomeConfig;
use crate::services::{BiomeCatalog, BiomePalette};
use crate::structs::biome::{BiomeHighlight, BiomeKeyAction};
use crate::structs::manager::ManagerSignal;

// which biome the game is asked to highlight. A changed setting counts once it has stayed the same for
// SETTLE_SECONDS, so a dragged color does not rebuild the world on each step. A press of the key counts at once
pub struct BiomeHighlighter {
    // the highlight switch as saved
    is_on: bool,
    // what the target and its color give with the switch on; None with no known target
    choice: Option<BiomeHighlight>,
    // what the settings that count ask for
    counted: Option<BiomeHighlight>,
    // a change that does not count yet, and the time of the first frame that saw it
    pending: Option<(Option<BiomeHighlight>, Option<f64>)>,
    is_disabled: bool,
}

impl BiomeHighlighter {
    const SETTLE_SECONDS: f64 = 0.5;

    // the settings of the start count at once
    pub fn new(config: &BiomeConfig) -> Self {
        let choice = Self::choice_of(config);
        let counted = choice.filter(|_| config.highlight);
        Self { is_on: config.highlight, choice, counted, pending: None, is_disabled: false }
    }

    // turning the highlight off counts at once, every other change after the wait
    pub fn apply_config(&mut self, config: &BiomeConfig) {
        self.is_on = config.highlight;
        self.choice = Self::choice_of(config);
        if !config.highlight {
            self.counted = None;
            self.pending = None;
            return;
        }
        let next = self.choice;
        let latest = self.pending.map_or(self.counted, |(pending, _)| pending);
        if next != latest {
            self.pending = (next != self.counted).then_some((next, None));
        }
    }

    // what a press of the key asks for; None while the mod is disabled
    pub fn key(&self) -> Option<BiomeKeyAction> {
        if self.is_disabled {
            return None;
        }
        Some(match self.choice {
            Some(_) => BiomeKeyAction::Turn(!self.is_on),
            None => BiomeKeyAction::Refuse,
        })
    }

    // the switch was saved after a press of the key
    pub fn saved(&mut self, is_on: bool) {
        self.is_on = is_on;
        self.counted = self.choice.filter(|_| is_on);
        self.pending = None;
    }

    pub fn signal(&mut self, signal: ManagerSignal) {
        match signal {
            ManagerSignal::Disabled => self.is_disabled = true,
            ManagerSignal::Enabled => self.is_disabled = false,
            _ => {}
        }
    }

    pub fn frame(&mut self, time_seconds: f64) {
        let Some((next, since)) = self.pending else {
            return;
        };
        let since = since.unwrap_or(time_seconds);
        if time_seconds - since >= Self::SETTLE_SECONDS {
            self.counted = next;
            self.pending = None;
        } else {
            self.pending = Some((next, Some(since)));
        }
    }

    pub fn wanted(&self) -> Option<BiomeHighlight> {
        self.counted.filter(|_| !self.is_disabled)
    }

    fn choice_of(config: &BiomeConfig) -> Option<BiomeHighlight> {
        let name = BiomeCatalog::NAMES.into_iter().find(|name| *name == config.target)?;
        let default = BiomePalette::default_of(name);
        let color = Self::bytes(config.colors.get(name).copied().unwrap_or(default.tint));
        let line_color = Self::bytes(config.line_colors.get(name).copied().unwrap_or(default.line));
        Some(BiomeHighlight { name, color, line_color, lines: config.lines })
    }

    fn bytes([red, green, blue, _]: [f32; 4]) -> [u8; 3] {
        [red, green, blue].map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u8)
    }
}
