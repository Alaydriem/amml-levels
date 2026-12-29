use levels_core::audio::OutputUse;

#[test]
fn a_replacement_output_plays_one_sound() {
    let mut replacement = OutputUse::new(false);

    assert!(replacement.take());
    assert!(!replacement.take());
}

#[test]
fn the_default_output_plays_every_sound() {
    let mut default = OutputUse::new(true);

    assert!((0..3).all(|_| default.take()));
}
