//! Windows: the `brightness` crate covers laptop panels (IOCTL_VIDEO_*_DISPLAY_BRIGHTNESS)
//! and external monitors (DDC/CI through the Monitor Configuration API).

use anyhow::Context;
use brightness::blocking::{Brightness, BrightnessDevice};

use super::{Display, Label};

pub fn enumerate() -> Vec<Box<dyn Display>> {
    brightness::blocking::brightness_devices()
        .filter_map(|dev| match dev {
            Ok(dev) => {
                // The device path (e.g. `\\.\DISPLAY1`) is stable while connected.
                let id = format!("win:{}", dev.device_name().unwrap_or_default());
                let name = dev
                    .friendly_device_name()
                    .or_else(|_| dev.device_name())
                    .unwrap_or_else(|_| "Display".to_owned());
                Some(Box::new(Win { dev, id, name }) as Box<dyn Display>)
            }
            Err(e) => {
                log::warn!("display skipped: {e}");
                None
            }
        })
        .collect()
}

struct Win {
    dev: BrightnessDevice,
    id: String,
    name: String,
}

impl Display for Win {
    fn id(&self) -> String {
        self.id.clone()
    }
    fn label(&self) -> Label {
        Label::Named(self.name.clone())
    }
    fn get(&mut self) -> anyhow::Result<u8> {
        Ok(self.dev.get().context("reading brightness")?.min(100) as u8)
    }
    fn set(&mut self, percent: u8) -> anyhow::Result<()> {
        self.dev
            .set(u32::from(percent))
            .context("setting brightness")
    }
}
