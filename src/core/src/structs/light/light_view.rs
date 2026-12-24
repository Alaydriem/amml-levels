// the sky darkness of full night in clear weather
const NIGHT_SKY_DARKEN: u8 = 11;

// which light the numbers show; the key steps through the views in order
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LightView {
    #[default]
    Off,
    // the light at the current time of day
    Current,
    // the light each block has at full night, at any time of day
    Night,
}

impl LightView {
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Current,
            Self::Current => Self::Night,
            Self::Night => Self::Off,
        }
    }

    // the sky darkness the numbers are computed with; `current` is that of the time of day
    pub fn sky_darken(self, current: u8) -> u8 {
        match self {
            Self::Off | Self::Current => current,
            Self::Night => NIGHT_SKY_DARKEN,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Current => "current",
            Self::Night => "night",
        }
    }
}
