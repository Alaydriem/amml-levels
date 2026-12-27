// a single low note: what was asked for was not done. It is generated at the rate of the sound device, so it needs no
// sound file and no resampling
pub struct BlockedTone;

impl BlockedTone {
    const FREQUENCY: f32 = 220.0;
    // (harmonic multiple, relative amplitude)
    const PARTIALS: [(f32, f32); 2] = [(1.0, 1.0), (2.0, 0.25)];
    const DECAY_SECONDS: f32 = 0.04;
    // a hard start on a sine is a click
    const ATTACK_SECONDS: f32 = 0.004;
    // peak after normalisation, at full volume
    const PEAK: f32 = 0.25;
    const DURATION_SECONDS: f32 = 0.22;
    // percent
    const VOLUME: u8 = 60;

    // interleaved samples, the same signal on every channel
    pub fn samples(sample_rate: u32, channels: u16) -> Vec<f32> {
        let rate = sample_rate.max(1) as f32;
        let frames = (rate * Self::DURATION_SECONDS).ceil() as usize;
        let mono: Vec<f32> = (0..frames).map(|frame| Self::value_at(frame as f32 / rate)).collect();
        // the partials add up at the attack, so the peak is measured and not computed
        let peak = mono.iter().fold(0.0f32, |peak, value| peak.max(value.abs()));
        let gain = if peak > 0.0 { Self::PEAK * f32::from(Self::VOLUME) / 100.0 / peak } else { 0.0 };
        let channels = usize::from(channels.max(1));
        mono.into_iter().flat_map(|value| std::iter::repeat_n(value * gain, channels)).collect()
    }

    fn value_at(seconds: f32) -> f32 {
        let envelope = (-seconds / Self::DECAY_SECONDS).exp() * (seconds / Self::ATTACK_SECONDS).min(1.0);
        Self::PARTIALS
            .iter()
            .map(|(multiple, amplitude)| {
                (std::f32::consts::TAU * Self::FREQUENCY * multiple * seconds).sin() * amplitude * envelope
            })
            .sum()
    }
}
