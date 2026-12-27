use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use alaydriem_levels::services::CuePlayer;

use crate::support::fake_cue_output::FakeCueOutput;

#[test]
fn a_full_biome_sound_queue_drops_new_sounds_and_the_caller_never_waits() {
    let (release, gate) = mpsc::channel();
    let output = FakeCueOutput { gate: Some(gate), ..FakeCueOutput::default() };
    let plays = Arc::clone(&output.plays);
    let player = CuePlayer::start(output);

    for _ in 0..100 {
        player.play();
    }
    drop(release);
    drop(player);

    // the queue, and at most one sound already being played
    let played = plays.load(Ordering::SeqCst);
    assert!((CuePlayer::QUEUE..=CuePlayer::QUEUE + 1).contains(&played), "{played}");
}

#[test]
fn dropping_the_biome_sound_player_ends_its_thread() {
    let output = FakeCueOutput::default();
    let closed = Arc::clone(&output.closed);
    let player = CuePlayer::start(output);

    drop(player);

    assert!(closed.load(Ordering::SeqCst), "the thread has closed the output and ended");
}

#[test]
fn a_biome_sound_device_that_hangs_does_not_block_the_stop() {
    let (entered, inside) = mpsc::channel();
    let (release, hang) = mpsc::channel();
    let output = FakeCueOutput { hang: Some((entered, hang)), ..FakeCueOutput::default() };
    let closed = Arc::clone(&output.closed);
    let player = CuePlayer::start(output);
    player.play();
    inside.recv_timeout(Duration::from_secs(5)).unwrap();

    let start = Instant::now();
    drop(player);
    let waited = start.elapsed();

    assert!(waited >= CuePlayer::STOP_LIMIT && waited < Duration::from_secs(2), "{waited:?}");
    // the thread ends once the device answers
    drop(release);
    while !closed.load(Ordering::SeqCst) {
        assert!(start.elapsed() < Duration::from_secs(10), "the sound thread did not end");
        std::thread::yield_now();
    }
}
