use serde::Deserialize;

// how the white lines are drawn on the highlighted blocks
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BiomeLines {
    // one outline around faces that lie flat together
    #[default]
    Flat,
    // a fixed grid of 4 blocks
    Grid,
}
