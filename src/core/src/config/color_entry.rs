use serde::Deserialize;
use serde::de::IgnoredAny;

// one hand-written entry of `biome.colors` or `biome.line_colors`: a color, or a value that is not four numbers
#[derive(Deserialize)]
#[serde(untagged)]
pub(crate) enum ColorEntry {
    Color([f32; 4]),
    Wrong(IgnoredAny),
}
