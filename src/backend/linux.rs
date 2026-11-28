//! Linux: laptop panels via `/sys/class/backlight` (written through systemd-logind, so no
//! root is needed) and external monitors via DDC/CI over `/dev/i2c-*`.

use anyhow::Context;
use brightness::blocking::{Brightness, BrightnessDevice};

use super::{Display, Label, ddc_common};

pub fn enumerate() -> Vec<Box<dyn Display>> {
    let mut out: Vec<Box<dyn Display>> = Vec::new();

    for dev in brightness::blocking::brightness_devices() {
        match dev {
            Ok(dev) => {
                let id = format!("backlight:{}", dev.device_name().unwrap_or_default());
                out.push(Box::new(Backlight { dev, id }));
            }
            Err(e) => log::warn!("backlight device skipped: {e}"),
        }
    }

    for mut d in ddc_hi::Display::enumerate() {
        match ddc_common::get(&mut d.handle) {
            Ok((_, max)) => {
                let name = d
                    .info
                    .model_name
                    .clone()
                    .or_else(|| d.info.manufacturer_id.clone())
                    .unwrap_or_else(|| format!("Monitor {}", d.info.id));
                out.push(Box::new(External {
                    id: format!("i2c:{}", d.info.id),
                    inner: d,
                    name,
                    max,
                }));
            }
            // Busses that don't answer DDC/CI (e.g. the laptop panel's EDID bus) are skipped.
            Err(e) => log::info!("i2c display {} skipped: {e:#}", d.info.id),
        }
    }

    out
}

struct Backlight {
    dev: BrightnessDevice,
    id: String,
}

impl Display for Backlight {
    fn id(&self) -> String {
        self.id.clone()
    }
    fn label(&self) -> Label {
        Label::BuiltIn
    }
    fn get(&mut self) -> anyhow::Result<u8> {
        Ok(self.dev.get().context("reading backlight")?.min(100) as u8)
    }
    fn set(&mut self, percent: u8) -> anyhow::Result<()> {
        self.dev
            .set(u32::from(percent))
            .context("setting backlight")
    }
}

struct External {
    id: String,
    inner: ddc_hi::Display,
    name: String,
    max: u16,
}

impl Display for External {
    fn id(&self) -> String {
        self.id.clone()
    }
    fn label(&self) -> Label {
        Label::Named(self.name.clone())
    }
    fn get(&mut self) -> anyhow::Result<u8> {
        let (pct, max) = ddc_common::get(&mut self.inner.handle)?;
        self.max = max;
        Ok(pct)
    }
    fn set(&mut self, percent: u8) -> anyhow::Result<()> {
        ddc_common::set(&mut self.inner.handle, percent, self.max)
    }
}
