use serde::Deserialize;

// which mobs get a name: the one nearest the screen center, the close ones, or none
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MobLabelMode {
    #[default]
    Aimed,
    Near,
    None,
}
