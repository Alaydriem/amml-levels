use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;

use alaydriem_levels::traits::CueOutput;

// a sound output that counts what it is given. `fails` makes it refuse to open; `failed_opens` and `failed_plays` make
// only that many of the first opens or plays fail; `gate` holds each play until the test lets it through. `hang` makes
// `open` report that it is inside and then wait to be let go, for at most five seconds, so no test leaves a stuck thread
#[derive(Default)]
pub struct FakeCueOutput {
    // every call to `open`, also the failed ones
    pub opens: Arc<AtomicUsize>,
    // the plays that succeeded
    pub plays: Arc<AtomicUsize>,
    pub closed: Arc<AtomicBool>,
    pub fails: bool,
    pub failed_opens: usize,
    pub failed_plays: usize,
    pub gate: Option<Receiver<()>>,
    pub hang: Option<(Sender<()>, Receiver<()>)>,
}

impl CueOutput for FakeCueOutput {
    fn open(&mut self) -> Result<(u32, u16), String> {
        if let Some((entered, release)) = &self.hang {
            // a test that has gone away has nobody to tell, and lets go of `release`
            let _ = entered.send(());
            let _ = release.recv_timeout(Duration::from_secs(5));
        }
        let earlier = self.opens.fetch_add(1, Ordering::SeqCst);
        if self.fails || earlier < self.failed_opens { Err("no sound device".to_string()) } else { Ok((48_000, 2)) }
    }

    fn play(&mut self, _samples: Vec<f32>) -> Result<(), String> {
        if let Some(gate) = &self.gate {
            // an error means the test has let go of the gate, so nothing is held any more
            let _ = gate.recv();
        }
        if self.failed_plays > 0 {
            self.failed_plays -= 1;
            return Err("sound device was lost".to_string());
        }
        self.plays.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn close(&mut self) {
        self.closed.store(true, Ordering::SeqCst);
    }
}
