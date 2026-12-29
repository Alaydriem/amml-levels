// the two colors of one biome highlight, RGBA in 0..=1
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BiomeColors {
    pub tint: [f32; 4],
    pub line: [f32; 4],
}
