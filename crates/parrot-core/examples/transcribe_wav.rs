//! Transcribes a WAV file with an installed model, feeding it in 100 ms
//! chunks exactly as live microphone audio would arrive, and reports how fast
//! the model runs compared to real time.
//!
//! ```text
//! cargo run --release -p parrot-core --example transcribe_wav -- <model-dir> <audio.wav> [language]
//! ```
//!
//! `language` is a code such as `pt` and defaults to automatic detection.

use std::env;
use std::error::Error;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use parrot_core::{Language, ModelFiles, Processor, Transcriber};

const CHUNK_SECONDS: f32 = 0.1;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let (model_dir, wav_path, language) = match args.as_slice() {
        [model_dir, wav_path] => (model_dir, wav_path, Language::Auto),
        [model_dir, wav_path, code] => (
            model_dir,
            wav_path,
            Language::from_code(code).ok_or("unknown language code; see language.rs")?,
        ),
        _ => return Err("usage: transcribe_wav <model-dir> <audio.wav> [language]".into()),
    };
    let (samples, sample_rate) = read_mono(Path::new(wav_path))?;

    let processor = Processor::best()?;
    let loading = Instant::now();
    let files = ModelFiles::in_dir(Path::new(model_dir));
    let transcriber = Arc::new(Transcriber::load(&files, &processor)?);
    println!(
        "model loaded into {} in {:.1}s",
        processor.description(),
        loading.elapsed().as_secs_f32()
    );

    let chunk_len = (sample_rate as f32 * CHUNK_SECONDS) as usize;
    let mut recognition = transcriber.start_recognition(language, sample_rate)?;
    let mut slowest_update = Duration::ZERO;
    let transcribing = Instant::now();
    for chunk in samples.chunks(chunk_len) {
        recognition.listen(chunk)?;
        let updating = Instant::now();
        if let Some(live) = recognition.update() {
            println!("  … {} [{}]", live.confirmed, live.tentative);
        }
        slowest_update = slowest_update.max(updating.elapsed());
    }
    let finishing = Instant::now();
    let text = recognition.finish()?;
    let finished_in = finishing.elapsed();
    let elapsed = transcribing.elapsed().as_secs_f32();
    let duration = samples.len() as f32 / sample_rate as f32;

    println!("\n{text}\n");
    println!(
        "{duration:.1}s of audio transcribed in {elapsed:.2}s (real-time factor {:.2})",
        elapsed / duration
    );
    println!(
        "slowest live update {} ms, final text {} ms after the end",
        slowest_update.as_millis(),
        finished_in.as_millis()
    );
    Ok(())
}

/// Reads a WAV file as mono samples in `-1.0..=1.0`, with their sample rate.
fn read_mono(path: &Path) -> Result<(Vec<f32>, u32), hound::Error> {
    let mut reader = hound::WavReader::open(path)?;
    let spec = reader.spec();
    let samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader.samples::<f32>().collect::<Result<_, _>>()?,
        hound::SampleFormat::Int => {
            let full_scale = (1_i64 << (spec.bits_per_sample - 1)) as f32;
            reader
                .samples::<i32>()
                .map(|sample| sample.map(|value| value as f32 / full_scale))
                .collect::<Result<_, _>>()?
        }
    };
    let mono = samples
        .chunks_exact(usize::from(spec.channels))
        .map(|frame| frame.iter().sum::<f32>() / frame.len() as f32)
        .collect();
    Ok((mono, spec.sample_rate))
}
