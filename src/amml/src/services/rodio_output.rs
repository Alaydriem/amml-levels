use std::num::{NonZeroU16, NonZeroU32};

use levels_core::audio::{OutputOrder, OutputUse};
use rodio::buffer::SamplesBuffer;
use rodio::cpal;
use rodio::cpal::traits::{DeviceTrait, HostTrait};
use rodio::{DeviceSinkBuilder, DeviceSinkError, MixerDeviceSink};

use crate::services::ErrorChain;
use crate::traits::CueOutput;
use crate::types::DeviceLost;

// a sound device through rodio, the default one when it opens; the sink must stay alive or the sound stops
#[derive(Default)]
pub struct RodioOutput {
    sink: Option<MixerDeviceSink>,
    rate: u32,
    channels: u16,
    lost: DeviceLost,
    allowed: OutputUse,
}

impl RodioOutput {
    pub fn new() -> Self {
        Self::default()
    }

    fn open_device(&mut self, device: cpal::Device) -> Result<(u32, u16), DeviceSinkError> {
        // a mark from an output that failed does not count against this one
        self.lost.reset();
        let lost = self.lost.clone();
        let builder = DeviceSinkBuilder::from_device(device)?.with_error_callback(move |error| {
            curia::warn!("sound device reported an error", { error: error.to_string() });
            lost.mark();
        });
        let mut sink = builder.open_sink_or_fallback()?;
        // the game owns the process; no message on drop
        sink.log_on_drop(false);
        let config = sink.config();
        self.rate = config.sample_rate().get();
        self.channels = config.channel_count().get();
        self.sink = Some(sink);
        Ok((self.rate, self.channels))
    }
}

impl CueOutput for RodioOutput {
    // tries the outputs in the order of `OutputOrder`
    fn open(&mut self) -> Result<(u32, u16), String> {
        let host = cpal::default_host();
        let (opened, failures) = OutputOrder::first_that_opens(
            || host.default_output_device().ok_or_else(|| ErrorChain::text(&DeviceSinkError::NoDevice)),
            || {
                let default_id = host.default_output_device().and_then(|device| device.id().ok());
                let devices = host.output_devices().map_err(|error| ErrorChain::text(&error))?;
                // the default output is in the list too and has been tried
                Ok(devices.filter(|device| default_id.is_none() || device.id().ok() != default_id).collect())
            },
            |device| self.open_device(device).map_err(|error| ErrorChain::text(&error)),
        );
        let Some((format, default_output)) = opened else { return Err(failures.join("; ")) };
        if !failures.is_empty() {
            curia::warn!("sound output opened after a failure", {
                failures: failures.join("; "),
                default_output: default_output,
            });
        }
        self.allowed = OutputUse::new(default_output);
        Ok(format)
    }

    fn play(&mut self, samples: Vec<f32>) -> Result<(), String> {
        if self.lost.is_lost() {
            return Err("sound device was lost".to_string());
        }
        if !self.allowed.take() {
            return Err("the replacement output has played its one sound".to_string());
        }
        let sink = self.sink.as_ref().ok_or("output is not open")?;
        let rate = NonZeroU32::new(self.rate).ok_or("sample rate is zero")?;
        let channels = NonZeroU16::new(self.channels).ok_or("channel count is zero")?;
        sink.mixer().add(SamplesBuffer::new(channels, rate, samples));
        Ok(())
    }

    fn close(&mut self) {
        self.sink = None;
    }
}
