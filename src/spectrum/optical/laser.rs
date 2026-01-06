use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc, Mutex};

/// Represents the state of the S/PDIF encoder.
/// This encoder generates a continuous, silent S/PDIF signal using biphase mark encoding.
pub struct SpdifEncoder {
    /// The audio sample rate of the output device (e.g., 48000.0 Hz).
    sample_rate: f32,
    /// The S/PDIF chip rate (twice the bit rate).
    chip_rate: f32,
    /// Phase accumulator, tracks position within the current audio sample.
    phase: f32,
    /// The current high/low state of the signal.
    level: f32,
    /// Current position in the S/PDIF block (0-383).
    subframe_index: u32,
    /// Current bit position within the 32-bit subframe (0-31).
    bit_index: u32,
    /// Position within the two "chips" that make up a single bit in biphase mark encoding.
    chip: u32,
}

/// S/PDIF Preamble constants.
const PREAMBLE_B: u32 = 0b11101000;
const PREAMBLE_M: u32 = 0b11100010;
const PREAMBLE_W: u32 = 0b11100100;

impl SpdifEncoder {
    /// Creates a new `SpdifEncoder`.
    pub fn new(sample_rate: f32) -> Self {
        let bit_rate = sample_rate * 2.0 * 32.0;
        let chip_rate = bit_rate * 2.0;
        Self {
            sample_rate,
            chip_rate,
            phase: 0.0,
            level: 1.0,
            subframe_index: 0,
            bit_index: 0,
            chip: 0,
        }
    }

    /// Generates the next sample of the S/PDIF audio stream.
    pub fn next_sample(&mut self) -> f32 {
        self.phase += self.chip_rate / self.sample_rate;
        let chips_to_process = self.phase.floor();
        self.phase = self.phase.fract();

        for _ in 0..chips_to_process as u32 {
            let bit = self.get_current_bit();

            if self.chip == 0 {
                // First chip of a bit: always transition.
                self.level = -self.level;
            } else if self.chip == 1 && bit == 1 {
                // Second chip of a '1' bit: transition again.
                self.level = -self.level;
            }

            // Advance state
            self.chip += 1;
            if self.chip >= 2 {
                self.chip = 0;
                self.bit_index += 1;
                if self.bit_index >= 32 {
                    self.bit_index = 0;
                    self.subframe_index = (self.subframe_index + 1) % 384;
                }
            }
        }
        self.level
    }

    /// Determines the value of the current bit based on the encoder's position.
    fn get_current_bit(&self) -> u8 {
        if self.bit_index < 4 {
            let preamble = if self.subframe_index == 0 {
                PREAMBLE_B
            } else if self.subframe_index % 2 == 0 {
                PREAMBLE_M
            } else {
                PREAMBLE_W
            };
            return ((preamble >> (3 - self.bit_index)) & 1) as u8;
        }
        // For a silent signal, all other data bits are 0.
        0
    }
}

pub fn start_spdif_transmission() -> Result<cpal::Stream, anyhow::Error> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| anyhow::anyhow!("No default output device found"))?;

    let mut supported_configs_range = device.supported_output_configs()
        .map_err(|e| anyhow::anyhow!("Error while querying configs: {}", e))?;
    
    let config: cpal::SupportedStreamConfig = supported_configs_range
        .find(|c| c.max_sample_rate() == cpal::SampleRate(48000))
        .map(|c| c.with_sample_rate(cpal::SampleRate(48000)))
        .or_else(|| {
            device.supported_output_configs()
                .ok()?
                .max_by(|a, b| a.max_sample_rate().cmp(&b.max_sample_rate()))
                .map(|c| c.with_max_sample_rate())
        })
        .ok_or_else(|| anyhow::anyhow!("No supported config found"))?;

    let channels = config.channels() as usize;

    let encoder = Arc::new(Mutex::new(SpdifEncoder::new(config.sample_rate().0 as f32)));

    let err_fn = |err| eprintln!("an error occurred on stream: {}", err);

    let stream = device.build_output_stream(
        &config.into(),
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            let mut encoder = encoder.lock().unwrap();
            for frame in data.chunks_mut(channels) {
                let value = encoder.next_sample();
                for sample in frame.iter_mut() {
                    *sample = value;
                }
            }
        },
        err_fn,
        None,
    )?;

    stream.play()?;
    Ok(stream)
}
