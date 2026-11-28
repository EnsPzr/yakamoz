//! Windows: the `brightness` crate covers laptop panels (IOCTL_VIDEO_*_DISPLAY_BRIGHTNESS)
//! and external monitors (DDC/CI through the Monitor Configuration API).

use std::collections::HashSet;

use anyhow::Context;
use brightness::blocking::{Brightness, BrightnessDevice, windows::BrightnessExt};

use super::{Display, Label};

pub fn enumerate() -> Vec<Box<dyn Display>> {
    let internal = internal_device_paths();
    brightness::blocking::brightness_devices()
        .filter_map(|dev| match dev {
            Ok(dev) => {
                // The device name (e.g. `\\.\DISPLAY1\Monitor0`) is stable while connected.
                let id = format!("win:{}", dev.device_name().unwrap_or_default());
                let built_in = dev
                    .device_path()
                    .is_ok_and(|p| internal.contains(&p.to_lowercase()));
                let label = if built_in {
                    Label::BuiltIn
                } else {
                    Label::Named(
                        dev.friendly_device_name()
                            .ok()
                            .filter(|n| !n.trim().is_empty())
                            .or_else(|| dev.device_name().ok())
                            .unwrap_or_else(|| "Display".to_owned()),
                    )
                };
                Some(Box::new(Win { dev, id, label }) as Box<dyn Display>)
            }
            Err(e) => {
                log::warn!("display skipped: {e}");
                None
            }
        })
        .collect()
}

/// Device paths (lower-cased) of the panels built into the machine, from the display
/// configuration's output technology (internal / embedded DisplayPort / embedded UDI).
fn internal_device_paths() -> HashSet<String> {
    use windows::Win32::{
        Devices::Display::{
            DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME, DISPLAYCONFIG_MODE_INFO,
            DISPLAYCONFIG_MODE_INFO_TYPE_TARGET,
            DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED,
            DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_UDI_EMBEDDED,
            DISPLAYCONFIG_PATH_INFO, DISPLAYCONFIG_TARGET_DEVICE_NAME, DisplayConfigGetDeviceInfo,
            GetDisplayConfigBufferSizes, QDC_ONLY_ACTIVE_PATHS, QueryDisplayConfig,
        },
        Foundation::ERROR_SUCCESS,
    };

    let mut found = HashSet::new();
    let (mut paths_len, mut modes_len) = (0u32, 0u32);
    // SAFETY: Win32 calls with correctly sized, owned buffers.
    unsafe {
        if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut paths_len, &mut modes_len)
            != ERROR_SUCCESS
        {
            return found;
        }
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); paths_len as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); modes_len as usize];
        if QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &mut paths_len,
            paths.as_mut_ptr(),
            &mut modes_len,
            modes.as_mut_ptr(),
            None,
        ) != ERROR_SUCCESS
        {
            return found;
        }
        modes.truncate(modes_len as usize);
        for mode in modes
            .iter()
            .filter(|m| m.infoType == DISPLAYCONFIG_MODE_INFO_TYPE_TARGET)
        {
            let mut name = DISPLAYCONFIG_TARGET_DEVICE_NAME::default();
            name.header.size = std::mem::size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>() as u32;
            name.header.adapterId = mode.adapterId;
            name.header.id = mode.id;
            name.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME;
            if DisplayConfigGetDeviceInfo(&mut name.header) != ERROR_SUCCESS.0 as i32 {
                continue;
            }
            let tech = name.outputTechnology;
            if tech == DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL
                || tech == DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED
                || tech == DISPLAYCONFIG_OUTPUT_TECHNOLOGY_UDI_EMBEDDED
            {
                let path = String::from_utf16_lossy(&name.monitorDevicePath);
                found.insert(path.trim_end_matches('\0').to_lowercase());
            }
        }
    }
    found
}

struct Win {
    dev: BrightnessDevice,
    id: String,
    label: Label,
}

impl Display for Win {
    fn id(&self) -> String {
        self.id.clone()
    }
    fn label(&self) -> Label {
        self.label.clone()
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
