use amm_core::services::DescriptorChecker;
use amm_core::services::settings::SchemaChecker;
use amm_core::structs::descriptor::{
    ApplyMode, Capability, Chord, ClaimMode, ColorEncoding, FieldKind, KeyScope, SettingField,
};
use amm_core::structs::settings::HclDocument;
use levels_core::config::{BiomeConfig, LevelsConfig};
use levels_core::services::BiomeCatalog;

const DESCRIPTOR: &str = include_str!("../descriptor.hcl");
const KEY_B: u32 = 0x42;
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
        ("biome", Capability::WorldDraw, KeyScope::Global, chord(KEY_B, false, false)),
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

#[test]
fn the_descriptor_lists_every_biome_of_the_catalog_and_one_color_each() {
    let descriptor = Fixture::checker().parse(DESCRIPTOR).expect("the descriptor parses and checks");
    let section = descriptor.settings.iter().find(|section| section.title == "Biome").expect("a Biome section");
    let fields: Vec<&SettingField> = section.fields.iter().collect();
    let paths: Vec<&str> = fields.iter().take(3).map(|field| field.path.as_str()).collect();
    assert_eq!(paths, ["biome.highlight", "biome.target", "biome.lines"]);
    assert!(fields.iter().all(|field| field.apply == ApplyMode::Live));

    let FieldKind::Enum { options, .. } = &fields[1].kind else { panic!("the target is a drop-down") };
    let mut listed: Vec<(String, String)> =
        BiomeCatalog::NAMES.iter().map(|name| (BiomeCatalog::label(name), name.to_string())).collect();
    listed.sort();
    listed.insert(0, ("None".to_string(), BiomeConfig::NO_TARGET.to_string()));
    let options: Vec<(String, String)> = options
        .iter()
        .map(|option| (option.label.clone(), option.value.as_str().unwrap_or_default().to_string()))
        .collect();
    assert_eq!(options, listed);
    assert_eq!(BiomeCatalog::label("lush_caves"), "Lush caves");
    assert_eq!(BiomeCatalog::label("hell"), "Nether wastes");

    let pairs = &fields[3..];
    assert_eq!(pairs.len(), BiomeCatalog::NAMES.len() * 2);
    let defaults = BiomeConfig::default();
    let mut names = Vec::new();
    for pair in pairs.chunks(2) {
        let name = pair[0].path.trim_start_matches("biome.colors.");
        assert!(BiomeCatalog::contains(name), "{name} is not in the catalog");
        names.push(name);
        let expected = [
            (format!("biome.colors.{name}"), "Tint color", defaults.colors[name]),
            (format!("biome.line_colors.{name}"), "Line color", defaults.line_colors[name]),
        ];
        for (field, (path, label, color)) in pair.iter().zip(expected) {
            assert_eq!(field.path, path);
            assert_eq!(field.label, label);
            assert_eq!(field.kind, FieldKind::Color { alpha: false, encoding: ColorEncoding::FloatArray4 });
            let rule = field.show_when.as_ref().map(|rule| (rule.field.as_str(), rule.equals.as_str()));
            assert_eq!(rule, Some(("biome.target", Some(name))), "{}", field.path);
            let written: Vec<f32> = field
                .default
                .as_array()
                .map(|channels| channels.iter().filter_map(|channel| channel.as_f64()).map(|c| c as f32).collect())
                .unwrap_or_default();
            assert_eq!(written, color, "{}", field.path);
        }
    }
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), BiomeCatalog::NAMES.len());
}
