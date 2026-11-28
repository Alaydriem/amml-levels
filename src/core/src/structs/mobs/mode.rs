use serde::Deserialize;

use super::MobGroup;

// which groups of mobs the key shows; the key steps through them in order
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MobMode {
    #[default]
    Off,
    Hostile,
    Friendly,
    All,
}

impl MobMode {
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Hostile,
            Self::Hostile => Self::Friendly,
            Self::Friendly => Self::All,
            Self::All => Self::Off,
        }
    }

    pub fn shows(self, group: MobGroup) -> bool {
        match self {
            Self::Off => false,
            Self::Hostile => group == MobGroup::Hostile,
            Self::Friendly => group == MobGroup::Friendly,
            Self::All => true,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Hostile => "hostile",
            Self::Friendly => "friendly",
            Self::All => "all",
        }
    }
}
