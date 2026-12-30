//! Finds the best thing in the computer to run a speech model on.

use std::sync::OnceLock;

use transcribe_cpp::{Device, DeviceType};

use crate::error::{Error, Result};

/// Memory a graphics card needs to hold the large model and its working space,
/// with some left for the rest of the system. Cards sold as 4 GB report a
/// little less.
const MEMORY_FOR_LARGE_MODEL: u64 = 3_800_000_000;

/// The graphics card or processor that speech models run on.
#[derive(Debug, Clone)]
pub struct Processor {
    device: Device,
}

impl Processor {
    /// The fastest one available: a graphics card, else graphics built into
    /// the processor, else the processor itself.
    pub fn best() -> Result<Self> {
        available()?
            .iter()
            .max_by_key(|device| (speed(device), device.memory_total))
            .map(|device| Self {
                device: device.clone(),
            })
            .ok_or(Error::NoProcessor)
    }

    /// What the system calls it, to show the user.
    pub fn description(&self) -> &str {
        &self.device.description
    }

    /// Whether the large model is quick enough on it to follow speech live.
    pub fn runs_large_model(&self) -> bool {
        speed(&self.device) == Speed::GraphicsCard
            && self.device.memory_total >= MEMORY_FOR_LARGE_MODEL
    }

    /// Whether it is a graphics card or graphics built into the processor.
    pub(crate) fn is_graphics(&self) -> bool {
        speed(&self.device) != Speed::Processor
    }

    pub(crate) fn device(&self) -> &Device {
        &self.device
    }
}

/// How fast a device is, slowest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Speed {
    Processor,
    IntegratedGraphics,
    GraphicsCard,
}

fn speed(device: &Device) -> Speed {
    match device.device_type {
        DeviceType::Gpu => Speed::GraphicsCard,
        // Apple silicon shares its memory with the processor, but computes
        // like a graphics card.
        _ if device.kind == "metal" => Speed::GraphicsCard,
        DeviceType::Igpu => Speed::IntegratedGraphics,
        _ => Speed::Processor,
    }
}

/// Every device in the computer. The libraries that drive them are loaded on
/// the first call, which must come before any model is loaded.
fn available() -> Result<&'static [Device]> {
    static DEVICES: OnceLock<Vec<Device>> = OnceLock::new();
    if let Some(devices) = DEVICES.get() {
        return Ok(devices);
    }
    transcribe_cpp::init_logging();
    transcribe_cpp::init_backends_default()?;
    Ok(DEVICES.get_or_init(|| {
        let devices = transcribe_cpp::devices();
        for device in &devices {
            log::info!(
                "found {} ({}, {} MB)",
                device.description,
                device.kind,
                device.memory_total / 1_000_000
            );
        }
        devices
    }))
}
