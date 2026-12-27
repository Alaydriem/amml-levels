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

#[test]
fn a_sound_whose_first_open_fails_plays_after_one_more_open() {
    let output = FakeCueOutput { failed_opens: 1, ..FakeCueOutput::default() };
    let (opens, plays) = (Arc::clone(&output.opens), Arc::clone(&output.plays));
    let player = CuePlayer::start(output);

    player.play();
    drop(player);

    assert_eq!((opens.load(Ordering::SeqCst), plays.load(Ordering::SeqCst)), (2, 1));
}

#[test]
fn a_sound_on_a_lost_output_plays_after_a_new_open() {
    let output = FakeCueOutput { failed_plays: 1, ..FakeCueOutput::default() };
    let (opens, plays) = (Arc::clone(&output.opens), Arc::clone(&output.plays));
    let player = CuePlayer::start(output);

    player.play();
    drop(player);

    assert_eq!((opens.load(Ordering::SeqCst), plays.load(Ordering::SeqCst)), (2, 1));
}

#[test]
fn a_sound_that_fails_twice_is_dropped_after_two_opens() {
    let output = FakeCueOutput { fails: true, ..FakeCueOutput::default() };
    let (opens, plays) = (Arc::clone(&output.opens), Arc::clone(&output.plays));
    let player = CuePlayer::start(output);

    player.play();
    drop(player);

    assert_eq!((opens.load(Ordering::SeqCst), plays.load(Ordering::SeqCst)), (2, 0));
}

#[test]
fn the_sound_after_a_dropped_one_tries_again() {
    let output = FakeCueOutput { failed_opens: 2, ..FakeCueOutput::default() };
    let (opens, plays) = (Arc::clone(&output.opens), Arc::clone(&output.plays));
    let player = CuePlayer::start(output);

    player.play();
    player.play();
    drop(player);

    assert_eq!((opens.load(Ordering::SeqCst), plays.load(Ordering::SeqCst)), (3, 1));
}
