use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::thread::JoinHandle;
use std::time::Duration;

use levels_core::audio::BlockedTone;

use crate::traits::CueOutput;

// plays the refusal tone on its own thread, so the game thread never waits for the sound device
pub struct CuePlayer {
    sender: Option<SyncSender<()>>,
    thread: Option<JoinHandle<()>>,
    // nothing is sent on it: it disconnects when the thread ends
    ended: Receiver<()>,
}

impl CuePlayer {
    // the sounds that wait to be played; a new sound on a full queue is dropped
    pub const QUEUE: usize = 4;
    // the longest the stop waits for the thread, which may sit in a call to a sound device that does not answer
    pub const STOP_LIMIT: Duration = Duration::from_millis(250);

    // starts the sound thread; the output opens at the first sound
    pub fn start<O: CueOutput>(output: O) -> Self {
        let (sender, receiver) = mpsc::sync_channel::<()>(Self::QUEUE);
        let (alive, ended) = mpsc::channel::<()>();
        let spawned = std::thread::Builder::new().name("levels-audio".to_string()).spawn(move || {
            // dropped after `run` has closed the output, or when it panics
            let _alive = alive;
            Self::run(output, receiver);
        });
        let thread = match spawned {
            Ok(handle) => Some(handle),
            Err(error) => {
                curia::warn!("sound thread did not start", { error: error.to_string() });
                None
            }
        };
        Self { sender: Some(sender), thread, ended }
    }

    // queues one sound; never waits
    pub fn play(&self) {
        if let Some(sender) = &self.sender {
            // a full queue already has sounds to play, and a thread that is gone plays none
            let _ = sender.try_send(());
        }
    }

    fn run<O: CueOutput>(mut output: O, receiver: Receiver<()>) {
        let mut format: Option<(u32, u16)> = None;
        // one warning for a run of failures; a success resets it
        let mut warned = false;
        while receiver.recv().is_ok() {
            // a sound that fails is tried once more at once, on a new output
            let played = Self::attempt(&mut output, &mut format).or_else(|first| {
                match Self::attempt(&mut output, &mut format) {
                    Ok(()) => {
                        curia::info!("sound played on a new output", { first_try: first });
                        Ok(())
                    }
                    Err(second) => Err((first, second)),
                }
            });
            match played {
                Ok(()) => warned = false,
                Err((first, second)) => {
                    if !warned {
                        warned = true;
                        curia::warn!("sound could not be played", { first_try: first, second_try: second });
                    }
                }
            }
        }
        output.close();
    }

    // plays the tone once, opening the output when `format` is empty; a failure closes the output
    fn attempt<O: CueOutput>(output: &mut O, format: &mut Option<(u32, u16)>) -> Result<(), String> {
        let opened = match *format {
            Some(known) => Ok(known),
            None => output.open(),
        };
        let played = opened.and_then(|(rate, channels)| {
            *format = Some((rate, channels));
            output.play(BlockedTone::samples(rate, channels))
        });
        if played.is_err() {
            output.close();
            *format = None;
        }
        played
    }
}

impl Drop for CuePlayer {
    // ends the thread: it plays what is queued, then stops. A thread that does not end in time is let go, so the game
    // thread never waits on the sound device for longer. The loader keeps the DLL mapped, so its code stays there
    fn drop(&mut self) {
        self.sender = None;
        let Some(thread) = self.thread.take() else { return };
        if self.ended.recv_timeout(Self::STOP_LIMIT) == Err(RecvTimeoutError::Timeout) {
            curia::warn!("sound thread did not stop in time and is left to end by itself");
            return;
        }
        // a thread that panicked has nothing left to clean up
        let _ = thread.join();
    }
}
