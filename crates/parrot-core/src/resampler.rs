//! Converts microphone audio to the sample rate the speech models listen at.

use rubato::audioadapter_buffers::direct::InterleavedSlice;
use rubato::{Fft, FixedSync, Resampler as _};

use crate::error::{Error, Result};

/// Sample rate of the audio the models take.
pub(crate) const MODEL_SAMPLE_RATE: usize = 16_000;

/// Samples converted at a time: about 20 ms at the usual 48 kHz.
const CHUNK: usize = 1024;

/// Converts a stream of mono audio to [`MODEL_SAMPLE_RATE`], piece by piece.
#[derive(Debug)]
pub(crate) struct Resampler {
    /// `None` when the microphone already records at the right rate.
    converter: Option<Fft<f32>>,
    /// Audio waiting for enough company to fill a chunk.
    waiting: Vec<f32>,
}

impl Resampler {
    pub(crate) fn new(sample_rate: u32) -> Result<Self> {
        let sample_rate = sample_rate as usize;
        let converter = (sample_rate != MODEL_SAMPLE_RATE)
            .then(|| Fft::new(sample_rate, MODEL_SAMPLE_RATE, CHUNK, 1, FixedSync::Input))
            .transpose()
            .map_err(|error| Error::Resampling(error.to_string()))?;
        Ok(Self {
            converter,
            waiting: Vec::new(),
        })
    }

    /// Takes the next piece of audio and returns what could be converted.
    pub(crate) fn process(&mut self, samples: &[f32]) -> Result<Vec<f32>> {
        let Some(converter) = &mut self.converter else {
            return Ok(samples.to_vec());
        };
        self.waiting.extend_from_slice(samples);

        let mut converted = Vec::new();
        let mut used = 0;
        loop {
            let needed = converter.input_frames_next();
            let Some(chunk) = self.waiting.get(used..used + needed) else {
                break;
            };
            converted.extend(convert(converter, chunk)?);
            used += needed;
        }
        self.waiting.drain(..used);
        Ok(converted)
    }

    /// Returns the audio still inside when the stream ends.
    pub(crate) fn flush(&mut self) -> Result<Vec<f32>> {
        let Some(converter) = &self.converter else {
            return Ok(Vec::new());
        };
        // Silence pushes out the last samples and the converter's own delay.
        let delay = (converter.output_delay() as f64 / converter.resample_ratio()).ceil() as usize;
        let silence = vec![0.0; delay + converter.input_frames_next()];
        self.process(&silence)
    }
}

fn convert(converter: &mut Fft<f32>, chunk: &[f32]) -> Result<Vec<f32>> {
    let input = InterleavedSlice::new(chunk, 1, chunk.len())
        .map_err(|error| Error::Resampling(error.to_string()))?;
    let output = converter
        .process(&input, None)
        .map_err(|error| Error::Resampling(error.to_string()))?;
    Ok(output.take_data())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(sample_rate: u32, seconds: f32) -> Vec<f32> {
        let len = (sample_rate as f32 * seconds) as usize;
        (0..len)
            .map(|i| (std::f32::consts::TAU * 440.0 * i as f32 / sample_rate as f32).sin() * 0.5)
            .collect()
    }

    fn rms(samples: &[f32]) -> f32 {
        (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
    }

    #[test]
    fn keeps_the_length_and_loudness_of_the_audio() {
        for sample_rate in [44_100, 48_000, 96_000] {
            let mut resampler = Resampler::new(sample_rate).unwrap();
            let mut converted = Vec::new();
            for piece in tone(sample_rate, 1.0).chunks(441) {
                converted.extend(resampler.process(piece).unwrap());
            }
            converted.extend(resampler.flush().unwrap());

            // Flushing adds a little silence, never cuts the end.
            assert!((16_000..18_000).contains(&converted.len()));
            assert!((rms(&converted[2_000..14_000]) - 0.5 / 2.0_f32.sqrt()).abs() < 0.01);
        }
    }

    #[test]
    fn leaves_audio_at_the_right_rate_alone() {
        let mut resampler = Resampler::new(16_000).unwrap();

        assert_eq!(resampler.process(&[0.1, 0.2]).unwrap(), [0.1, 0.2]);
        assert!(resampler.flush().unwrap().is_empty());
    }
}
