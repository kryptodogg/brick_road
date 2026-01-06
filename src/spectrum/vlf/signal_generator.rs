use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use anyhow::{Result, anyhow};
use std::sync::{Arc, Mutex};
use std::f32::consts::PI;

/// Generates a frame of sine wave samples, one for each channel/frequency.
pub struct VlfSignalGenerator {
    frequencies: Vec<f32>,
    sample_rate: f32,
    phases: Vec<f32>,
}

impl VlfSignalGenerator {
    pub fn new(frequencies: Vec<f32>, sample_rate: f32) -> Self {
        let phases = vec![0.0; frequencies.len()];
        Self {
            frequencies,
            sample_rate,
            phases,
        }
    }

    /// Generates the next frame of samples (one sample per channel).
    pub fn next_frame(&mut self) -> Vec<f32> {
        let mut frame = Vec::with_capacity(self.frequencies.len());
        for i in 0..self.frequencies.len() {
            // Simple low-pass filter effect to make it sound more "VLF-like"
            let amplitude = 1.0 - (self.frequencies[i] / (self.sample_rate / 2.0)).powf(0.5);
            let sample = (self.phases[i] * 2.0 * PI).sin() * amplitude;
            self.phases[i] = (self.phases[i] + self.frequencies[i] / self.sample_rate).fract();
            frame.push(sample);
        }
        frame
    }
}

/// Finds a specific CPAL output device by its name.
pub fn find_device(host: &cpal::Host, device_name: &str) -> Option<cpal::Device> {
    let devices = match host.output_devices() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Error enumerating output devices: {}", e);
            return None;
        }
    };

    for device in devices {
        if let Ok(name) = device.name() {
            if name.trim().eq_ignore_ascii_case(device_name.trim()) {
                println!("Found audio device: {}", name);
                return Some(device);
            }
        }
    }
    None
}

/// Starts a multi-channel VLF stream on a specific device.
pub fn start_vlf_stream(device: cpal::Device, frequencies: Vec<f32>) -> Result<cpal::Stream> {
    let channel_count = frequencies.len() as u16;
    let mut supported_configs = device.supported_output_configs()?
        .filter(|c| c.channels() == channel_count);
    
    let config = supported_configs
        .next()
        .ok_or_else(|| anyhow!("No supported output config found for {} channels", channel_count))?
        .with_max_sample_rate();

    let sample_rate = config.sample_rate().0 as f32;
    let channels = config.channels() as usize;

    let generator = Arc::new(Mutex::new(VlfSignalGenerator::new(frequencies, sample_rate)));

    let err_fn = |err| eprintln!("An error occurred on the VLF audio stream: {}", err);

    let stream = device.build_output_stream(
        &config.into(),
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            let mut signal_gen = generator.lock().unwrap();
            for frame_chunk in data.chunks_mut(channels) {
                let frame_values = signal_gen.next_frame();
                for (sample, value) in frame_chunk.iter_mut().zip(frame_values.iter()) {
                    *sample = *value;
                }
            }
        },
        err_fn,
        None,
    )?;

    stream.play()?;
    println!("VLF stream started with {} channels at {} Hz on device: {}", channels, sample_rate, device.name().unwrap_or_else(|_| "Unknown".into()));
    Ok(stream)
}
