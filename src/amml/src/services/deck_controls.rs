use amm_client::control::{ControlId, ControlKind, ControlSet, ControlSpec, ControlState, ControlText};
use amm_client::link::ManagerLink;
use levels_core::services::LevelsController;
use levels_core::structs::light::LightView;
use levels_core::structs::manager::ManagerSignal;
use levels_core::structs::marker::BorderMode;
use levels_core::structs::mobs::MobMode;

use crate::services::ManagerSession;

// the keys the mod shows on a deck. The id of each is the id of a keybind of the descriptor, so the key takes the
// place of the button the manager makes for that bind
pub struct DeckControls {
    set: ControlSet,
}

impl DeckControls {
    const ACCENT: Option<&'static str> = Some("#FFCF4D");

    // in the order of `ACTIONS` and of the states of `sync`
    const SPECS: [ControlSpec; 7] = [
        ControlSpec {
            icon: Some(include_str!("../../icons/controls/light.svg")),
            accent: Self::ACCENT,
            ..ControlSpec::new("toggle", "Light", ControlKind::Choice)
        },
        ControlSpec {
            icon: Some(include_str!("../../icons/controls/borders.svg")),
            accent: Self::ACCENT,
            ..ControlSpec::new("borders", "Borders", ControlKind::Choice)
        },
        ControlSpec {
            icon: Some(include_str!("../../icons/controls/mobs.svg")),
            accent: Self::ACCENT,
            ..ControlSpec::new("mobs", "Mobs", ControlKind::Choice)
        },
        ControlSpec {
            icon: Some(include_str!("../../icons/controls/info.svg")),
            accent: Self::ACCENT,
            ..ControlSpec::new("info", "Info", ControlKind::Toggle)
        },
        ControlSpec {
            icon: Some(include_str!("../../icons/controls/sphere_drop.svg")),
            accent: Self::ACCENT,
            ..ControlSpec::new("sphere_drop", "Drop sphere", ControlKind::Button)
        },
        ControlSpec {
            icon: Some(include_str!("../../icons/controls/sphere_remove.svg")),
            accent: Self::ACCENT,
            ..ControlSpec::new("sphere_remove", "Remove sphere", ControlKind::Button)
        },
        ControlSpec {
            icon: Some(include_str!("../../icons/controls/sphere_clear.svg")),
            accent: Self::ACCENT,
            ..ControlSpec::new("sphere_clear", "Clear spheres", ControlKind::Button)
        },
    ];

    // the keybind each key stands for
    const ACTIONS: [u16; 7] = [
        ManagerSession::TOGGLE_ACTION,
        ManagerSession::BORDERS_ACTION,
        ManagerSession::MOBS_ACTION,
        ManagerSession::INFO_ACTION,
        ManagerSession::SPHERE_DROP_ACTION,
        ManagerSession::SPHERE_REMOVE_ACTION,
        ManagerSession::SPHERE_CLEAR_ACTION,
    ];

    pub fn new() -> Self {
        Self { set: ControlSet::new(&Self::SPECS) }
    }

    // once per client tick: what core holds now. A tick with no change sends nothing and allocates nothing
    pub fn sync(&mut self, link: &ManagerLink, controller: &LevelsController) {
        let light = controller.light_view();
        let borders = controller.border_mode();
        let mobs = controller.mobs().mode();
        let states = [
            Self::choice(
                light.as_str(),
                light != LightView::Off,
                controller.is_available(ManagerSignal::TogglePressed),
            ),
            Self::choice(
                borders.as_str(),
                borders != BorderMode::Off,
                controller.is_available(ManagerSignal::BordersPressed),
            ),
            Self::choice(mobs.as_str(), mobs != MobMode::Off, controller.is_available(ManagerSignal::MobsPressed)),
            Self::key(controller.info().is_shown(), controller.is_available(ManagerSignal::InfoPressed)),
            Self::key(false, controller.is_available(ManagerSignal::SphereDropPressed)),
            Self::key(false, controller.is_available(ManagerSignal::SphereRemovePressed)),
            Self::key(false, controller.is_available(ManagerSignal::SphereClearPressed)),
        ];
        self.set.sync(link, &states);
    }

    // the keybind a press of `control` stands for
    pub fn action(&self, control: ControlId) -> Option<u16> {
        self.set.action(control).and_then(|index| Self::ACTIONS.get(index).copied())
    }

    fn key(on: bool, available: bool) -> ControlState {
        ControlState { on, available, ..ControlState::new() }
    }

    // the mode as the key shows it, with a capital first letter
    fn choice(mode: &str, on: bool, available: bool) -> ControlState {
        let mut rest = mode.chars();
        let text = match rest.next() {
            Some(first) => ControlText::new(format_args!("{}{}", first.to_ascii_uppercase(), rest.as_str())),
            None => ControlText::EMPTY,
        };
        ControlState { text, ..Self::key(on, available) }
    }
}

impl Default for DeckControls {
    fn default() -> Self {
        Self::new()
    }
}
