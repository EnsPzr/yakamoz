//! Shared DDC/CI helpers (VCP feature 0x10 = luminance) used by the Linux and macOS backends.

use std::{thread, time::Duration};

use anyhow::{Context, anyhow};
use ddc::Ddc;

const VCP_LUMINANCE: u8 = 0x10;
const ATTEMPTS: usize = 3;
const RETRY_DELAY: Duration = Duration::from_millis(60);

/// Many monitors drop the occasional DDC packet, so every call is retried a few times.
fn retry<T, E: std::fmt::Display>(mut f: impl FnMut() -> Result<T, E>) -> anyhow::Result<T> {
    let mut last = String::new();
    for attempt in 0..ATTEMPTS {
        match f() {
            Ok(v) => return Ok(v),
            Err(e) => {
                last = e.to_string();
                if attempt + 1 < ATTEMPTS {
                    thread::sleep(RETRY_DELAY);
                }
            }
        }
    }
    Err(anyhow!(last))
}

/// Reads luminance and returns `(percent, raw_maximum)`.
pub fn get<D: Ddc>(ddc: &mut D) -> anyhow::Result<(u8, u16)>
where
    D::Error: std::fmt::Display,
{
    let v = retry(|| ddc.get_vcp_feature(VCP_LUMINANCE)).context("DDC/CI read failed")?;
    let max = v.maximum().max(1);
    let pct = (u32::from(v.value()) * 100 / u32::from(max)).min(100) as u8;
    Ok((pct, max))
}

/// Writes luminance as a percentage of the monitor's own maximum.
pub fn set<D: Ddc>(ddc: &mut D, percent: u8, max: u16) -> anyhow::Result<()>
where
    D::Error: std::fmt::Display,
{
    let raw = (u32::from(percent.min(100)) * u32::from(max) / 100) as u16;
    retry(|| ddc.set_vcp_feature(VCP_LUMINANCE, raw)).context("DDC/CI write failed")
}
