use crate::structs::biome::BiomeLines;

// what the game is asked to highlight
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BiomeHighlight {
    // short name, without the `minecraft:` prefix
    pub name: &'static str,
    // red, green, blue
    pub color: [u8; 3],
    // red, green, blue
    pub line_color: [u8; 3],
    pub lines: BiomeLines,
}
