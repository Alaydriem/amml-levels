use std::collections::HashSet;

use alaydriem_levels::types::LinkStage;
use amm_client::test_support::{ControlUpdate, FakeControlsTable};
use levels_core::structs::info::InfoMode;
use levels_core::structs::mobs::MobMode;

use crate::support::levels_rig::{BORDERS, INFO, LevelsRig, MOBS, TOGGLE};
use crate::support::runtime_rig::RuntimeRig;

// the deck keys of the mod, as the manager sees them
struct Deck {
    rig: RuntimeRig,
}

impl Deck {
    fn new(config: &str) -> Self {
        Self { rig: RuntimeRig::with_controls(config) }
    }

    // one press of the key, then one tick
    fn press(&self, control: &str) {
        self.step(control, 0);
    }

    fn step(&self, control: &str, step: i8) {
        FakeControlsTable::press(FakeControlsTable::id_of(control).unwrap(), step);
        self.rig.tick();
    }

    // what the key shows now
    fn state(&self, control: &str) -> ControlUpdate {
        let id = FakeControlsTable::id_of(control).unwrap().0;
        FakeControlsTable::states().into_iter().rfind(|state| state.id == id).unwrap()
    }

    fn shows(&self, control: &str) -> (String, bool) {
        let state = self.state(control);
        (state.text, state.on)
    }

    fn info_mode(&self) -> Option<InfoMode> {
        self.rig.runtime.inspect(|state| match &state.stage {
            LinkStage::Running(overlay) => Some(overlay.controller().info().mode()),
            _ => None,
        })
    }

    fn markers(&self) -> usize {
        self.rig.runtime.inspect(|state| match &state.stage {
            LinkStage::Running(overlay) => overlay.controller().marker_count(),
            _ => 0,
        })
    }
}

fn shown(text: &str, on: bool) -> (String, bool) {
    (text.to_owned(), on)
}

#[test]
fn the_keys_take_the_place_of_the_keybind_buttons_but_not_of_the_biome_one() {
    let _deck = Deck::new("");

    let ids: Vec<String> = FakeControlsTable::published().into_iter().map(|control| control.id).collect();

    assert_eq!(ids, ["toggle", "borders", "mobs", "info", "sphere_drop", "sphere_remove", "sphere_clear"]);
    let distinct: HashSet<&String> = ids.iter().collect();
    assert_eq!(distinct.len(), ids.len(), "two keys with one id");
    for id in &ids {
        assert!(FakeControlsTable::id_of(id).is_some(), "the manager refused {id}");
    }
}

#[test]
fn light_steps_off_current_night() {
    let deck = Deck::new("");
    let mut seen = vec![deck.shows("toggle")];
    for _ in 0..3 {
        deck.press("toggle");
        seen.push(deck.shows("toggle"));
    }

    assert_eq!(seen, [shown("Off", false), shown("Current", true), shown("Night", true), shown("Off", false)]);

    deck.rig.press(TOGGLE);
    assert_eq!(deck.shows("toggle"), shown("Current", true), "the keyboard shows on the key");
}

#[test]
fn borders_and_mobs_show_their_mode() {
    let deck = Deck::new("");
    let mut borders = vec![deck.shows("borders")];
    for _ in 0..3 {
        deck.press("borders");
        borders.push(deck.shows("borders"));
    }
    let mut mobs = vec![deck.shows("mobs")];
    for _ in 0..4 {
        deck.press("mobs");
        mobs.push(deck.shows("mobs"));
    }

    assert_eq!(borders, [shown("Off", false), shown("Single", true), shown("Grid", true), shown("Off", false)]);
    assert_eq!(
        mobs,
        [shown("Off", false), shown("Hostile", true), shown("Friendly", true), shown("All", true), shown("Off", false)]
    );
    deck.rig.press(BORDERS);
    deck.rig.press(MOBS);
    assert_eq!(deck.shows("borders"), shown("Single", true));
    assert_eq!(deck.shows("mobs"), shown("Hostile", true));
    assert_eq!(deck.rig.mob_mode(), Some(MobMode::Hostile));
}

#[test]
fn a_sphere_press_does_the_same_as_the_key() {
    let deck = Deck::new("");
    assert!(deck.state("sphere_drop").available);
    assert!(!deck.state("sphere_remove").available, "there is no sphere to remove");
    assert!(!deck.state("sphere_clear").available);

    deck.press("sphere_drop");
    assert_eq!(deck.markers(), 1);
    assert_eq!(deck.rig.lines("info levels: sphere dropped").len(), 1);
    assert!(deck.state("sphere_remove").available);

    deck.press("sphere_remove");
    assert_eq!(deck.markers(), 0);
    assert_eq!(deck.rig.lines("info levels: sphere removed").len(), 1);

    deck.press("sphere_drop");
    deck.press("sphere_clear");
    assert_eq!(deck.markers(), 0);
    assert_eq!(deck.rig.lines("info levels: spheres cleared").len(), 1);
    assert!(!deck.state("sphere_clear").available);
}

#[test]
fn info_toggles_with_one_press_in_toggle_mode_and_in_hold_mode() {
    for (config, mode) in [("", InfoMode::Toggle), ("info {\n  mode = \"hold\"\n}\n", InfoMode::Hold)] {
        let deck = Deck::new(config);
        assert_eq!(deck.info_mode(), Some(mode));

        deck.press("info");
        assert!(deck.rig.info_shown(), "{config}");
        assert!(deck.state("info").on);

        deck.press("info");
        assert!(!deck.rig.info_shown(), "{config}");
        assert!(!deck.state("info").on);
    }
}

#[test]
fn outside_a_world_no_key_is_available_and_a_press_does_nothing() {
    let deck = Deck::new("");
    deck.rig.set_client(Default::default());
    deck.rig.tick();

    for control in ["toggle", "borders", "mobs", "info", "sphere_drop", "sphere_remove", "sphere_clear"] {
        assert!(!deck.state(control).available, "{control}");
        deck.press(control);
    }

    deck.rig.set_client(LevelsRig::in_world());
    deck.rig.tick();
    assert_eq!(deck.shows("toggle"), shown("Off", false));
    assert_eq!(deck.shows("borders"), shown("Off", false));
    assert_eq!(deck.shows("mobs"), shown("Off", false));
    assert!(!deck.state("info").on);
    assert_eq!(deck.markers(), 0);
}

#[test]
fn a_dial_step_does_nothing_on_a_key() {
    let deck = Deck::new("");

    deck.step("toggle", 1);
    deck.step("toggle", -1);

    assert_eq!(deck.shows("toggle"), shown("Off", false));
}

#[test]
fn remove_is_available_only_with_a_sphere_in_this_dimension() {
    let deck = Deck::new("");
    deck.press("sphere_drop");
    let mut nether = LevelsRig::in_world();
    nether.dimension = Some(1);
    deck.rig.set_client(nether);
    deck.rig.tick();

    assert!(!deck.state("sphere_remove").available, "the only sphere is in the overworld");
    assert!(deck.state("sphere_clear").available, "clear takes the spheres of every dimension");
    deck.press("sphere_remove");
    assert_eq!(deck.markers(), 1);

    deck.rig.set_client(LevelsRig::in_world());
    deck.rig.tick();
    assert!(deck.state("sphere_remove").available);
}

const HOLD: &str = "info {\n  mode = \"hold\"\n}\n";

#[test]
fn leaving_the_world_ends_an_info_panel_latched_by_a_press() {
    let deck = Deck::new(HOLD);
    assert_eq!(deck.info_mode(), Some(InfoMode::Hold));
    deck.press("info");
    assert!(deck.rig.info_shown());

    deck.rig.set_client(Default::default());
    deck.rig.tick();
    assert!(!deck.rig.info_shown());
    assert!(!deck.state("info").on);

    deck.rig.set_client(LevelsRig::in_world());
    deck.rig.tick();
    assert!(!deck.rig.info_shown(), "the panel does not come back by itself");
    deck.press("info");
    assert!(deck.rig.info_shown(), "the next press is a press again, not a release");
}

#[test]
fn a_keyboard_press_and_release_ends_a_latched_info_panel() {
    let deck = Deck::new(HOLD);
    assert_eq!(deck.info_mode(), Some(InfoMode::Hold));
    deck.press("info");

    deck.rig.press(INFO);
    assert!(deck.rig.info_shown());
    deck.rig.release(INFO);
    assert!(!deck.rig.info_shown());
    assert!(!deck.state("info").on);

    deck.press("info");
    assert!(deck.rig.info_shown(), "the next press is a press again, not a release");
}
