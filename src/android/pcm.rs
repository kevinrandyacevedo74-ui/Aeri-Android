//! Decoding, resampling and effects may take longer than an AAudio callback.
//! Keep a small, bounded reserve. Only the producer can wait for space.
use std::sync::mpsc::{Receiver, TryRecvError, sync_channel};

pub const RESERVE_MS: u32 = 120;

#[cfg(target_os = "android")]
pub fn media_rate() -> Option<std::num::NonZeroU32> {
    super::call("media-rate", "").ok()?.parse().ok()
}

const BLOCKS: usize = 8;
const MAX_SAMPLES: usize = 960;

pub struct Output {
    receiver: Receiver<[f32; MAX_SAMPLES]>,
    samples: [f32; MAX_SAMPLES],
    at: usize,
    len: usize,
    started: bool,
    recovering: bool,
    pub channels: std::num::NonZeroU16,
    pub rate: std::num::NonZeroU32,
}

impl Output {
    pub fn prepare<S>(source: S, channels: std::num::NonZeroU16, rate: std::num::NonZeroU32) -> Result<Self, S>
    where S: Iterator<Item = f32> + Send + 'static {
        let width = channels.get() as usize;
        if width > MAX_SAMPLES { return Err(source); }
        let len = (rate.get() as usize / 100).clamp(1, MAX_SAMPLES / width) * width;
        let capacity = (rate.get() as usize * width * RESERVE_MS as usize / 1000).div_ceil(len).clamp(BLOCKS, 32);
        let (tx, receiver) = sync_channel(capacity);
        // Pass ownership after creation, so a device at its thread limit
        // can still use the direct mixer.
        let (start, ready) = sync_channel::<S>(1);
        let spawn = std::thread::Builder::new().name("aeri-pcm".into()).spawn(move || {
            let Ok(mut source) = ready.recv() else { return };
            #[cfg(target_os = "android")]
            super::send("pcm-priority", "");
            let mut block = [0.; MAX_SAMPLES];
            loop {
                for sample in &mut block[..len] {
                    let Some(value) = source.next() else { return };
                    *sample = value;
                }
                if tx.send(block).is_err() { return; }
            }
        });
        if spawn.is_err() { return Err(source); }
        start.send(source).map_err(|e| e.0)?;
        Ok(Self { receiver, samples: [0.; MAX_SAMPLES], at: len, len, started: false, recovering: false, channels, rate })
    }
}

impl Iterator for Output {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.at == self.len {
            let width = self.channels.get() as usize;
            let frames = (self.rate.get() as usize / 500).clamp(1, self.len / width);
            match self.receiver.try_recv() {
                Ok(samples) => {
                    self.samples = samples;
                    self.at = 0;
                    if self.recovering {
                        for (i, frame) in self.samples[..frames * width].chunks_exact_mut(width).enumerate() {
                            let gain = (i + 1) as f32 / frames as f32;
                            for sample in frame { *sample *= gain; }
                        }
                        self.recovering = false;
                    }
                    self.started = true;
                }
                Err(TryRecvError::Empty) => {
                    // An underrun must neither block the callback nor skip the
                    // next source frame. Ramp each channel to zero over 2 ms,
                    // then retry at that cadence instead of polling every sample.
                    self.at = self.len - frames * width;
                    if self.started && !self.recovering {
                        for c in 0..width {
                            let last = self.samples[self.len - width + c];
                            for i in 0..frames {
                                self.samples[self.at + i * width + c] = last * ((frames - i - 1) as f32 / frames as f32);
                            }
                        }
                        self.recovering = true;
                    } else {
                        self.samples[self.at..self.len].fill(0.);
                    }
                }
                Err(TryRecvError::Disconnected) => return None,
            }
        }
        let sample = self.samples[self.at];
        self.at += 1;
        Some(sample)
    }
}
