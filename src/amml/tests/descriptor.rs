use amm_core::services::DescriptorChecker;
use amm_core::services::settings::SchemaChecker;
use amm_core::structs::descriptor::{Capability, Chord, ClaimMode, KeyScope};
use amm_core::structs::settings::HclDocument;
use levels_core::config::LevelsConfig;

const DESCRIPTOR: &str = include_str!("../descriptor.hcl");
const KEY_G: u32 = 0x47;
const KEY_J: u32 = 0x4A;
const KEY_L: u32 = 0x4C;
const KEY_N: u32 = 0x4E;
const KEY_T: u32 = 0x54;

struct Fixture;

impl Fixture {
    fn checker() -> DescriptorChecker {
        DescriptorChecker::new(128, 256)
    }
}

#[test]
fn descriptor_passes_the_manager_checker() {
    let descriptor = Fixture::checker().parse(DESCRIPTOR).expect("the descriptor parses and checks");

    assert_eq!(descriptor.namespace, "alaydriem");
    assert_eq!(descriptor.name, "levels");
    assert_eq!(descriptor.id(), "@alaydriem/levels");
    let claims: Vec<_> = descriptor.claims.iter().map(|claim| (claim.capability, claim.mode)).collect();
    assert_eq!(claims, [(Capability::WorldDraw, ClaimMode::Shared), (Capability::Hud, ClaimMode::Shared)]);
    let keybinds: Vec<_> = descriptor
        .keybinds
        .iter()
        .map(|keybind| (keybind.action.as_str(), keybind.capability, keybind.scope, keybind.default_chord))
        .collect();
    let chord = |key: u32, shift: bool, alt: bool| Chord { key, ctrl: false, shift, alt, f3: true };
    let expected = [
        ("toggle", Capability::WorldDraw, KeyScope::Global, chord(KEY_L, false, false)),
        ("borders", Capability::WorldDraw, KeyScope::Global, chord(KEY_G, false, false)),
        ("sphere_drop", Capability::WorldDraw, KeyScope::Global, chord(KEY_J, false, false)),
        ("sphere_remove", Capability::WorldDraw, KeyScope::Global, chord(KEY_J, true, false)),
        ("sphere_clear", Capability::WorldDraw, KeyScope::Global, chord(KEY_J, false, true)),
        ("info", Capability::Hud, KeyScope::Global, chord(KEY_T, false, false)),
        ("mobs", Capability::Hud, KeyScope::Global, chord(KEY_N, false, false)),
    ];
    assert_eq!(keybinds, expected);
}

#[test]
fn schema_defaults_match_core_defaults() {
    let descriptor = Fixture::checker().parse(DESCRIPTOR).expect("the descriptor parses and checks");

    let checked = SchemaChecker::check(&descriptor.settings, HclDocument::empty());
    let config: LevelsConfig = hcl::from_str(&checked.document.text()).expect("the default document parses");

    assert_eq!(config, LevelsConfig::default());
}

// Only a field the schema knows is put back to its default.
#[test]
fn a_bad_hidden_hud_value_falls_back_to_the_default() {
    let descriptor = Fixture::checker().parse(DESCRIPTOR).expect("the descriptor parses and checks");
    let document = HclDocument::new("show_with_hidden_hud = \"yes\"").expect("the document parses");

    let checked = SchemaChecker::check(&descriptor.settings, document);
    let config: LevelsConfig = hcl::from_str(&checked.document.text()).expect("the checked document parses");

    assert!(!config.show_with_hidden_hud);
}
