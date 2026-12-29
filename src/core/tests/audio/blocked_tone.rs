use levels_core::audio::BlockedTone;

const RATE: u32 = 48_000;

#[test]
fn the_biome_refusal_tone_is_short_quiet_and_the_same_on_each_channel() {
    let samples = BlockedTone::samples(RATE, 2);

    // 0.22 seconds, two channels
    assert_eq!(samples.len(), 10_560 * 2);
    assert!(samples.as_chunks::<2>().0.iter().all(|[left, right]| left == right));
    // a peak of 0.25 at a volume of 60 percent
    let peak = samples.iter().fold(0.0f32, |peak, sample| peak.max(sample.abs()));
    assert!((peak - 0.15).abs() < 0.001, "{peak}");
    // it starts and ends quietly, so it does not click
    assert_eq!(samples[0], 0.0);
    assert!(samples[samples.len() - 1].abs() < 0.002);
}
