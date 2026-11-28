//! Platform brightness backends.
//!
//! Every backend exposes the same tiny surface: enumerate the connected displays and
//! get / set their brightness as a percentage (0–100). Everything stays on the local
//! machine — no backend talks to the network.

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod ddc_common;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
use linux as platform;
#[cfg(target_os = "macos")]
use macos as platform;
#[cfg(target_os = "windows")]
use windows as platform;

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
compile_error!("Yakamoz supports macOS, Windows and Linux.");

/// How a display should be labelled in the UI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Label {
    /// The laptop's own panel. The UI shows a localized "Built-in display".
    BuiltIn,
    /// A human-readable model name, e.g. "DELL U2720Q".
    Named(String),
}

/// A display whose brightness Yakamoz can control.
pub trait Display {
    /// A stable identifier for as long as the display stays connected (e.g. the OS display
    /// id or device path), so commands never reach the wrong monitor after a re-scan.
    fn id(&self) -> String;
    fn label(&self) -> Label;
    /// Current brightness, 0–100.
    fn get(&mut self) -> anyhow::Result<u8>;
    /// Set brightness, 0–100.
    fn set(&mut self, percent: u8) -> anyhow::Result<()>;
}

/// Returns every controllable display that is currently connected.
pub fn enumerate() -> Vec<Box<dyn Display>> {
    platform::enumerate()
}
