// what one press of the biome key asks of the mod
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BiomeKeyAction {
    // save the highlight switch with this value
    Turn(bool),
    // there is no biome to highlight: change nothing and say so
    Refuse,
}
