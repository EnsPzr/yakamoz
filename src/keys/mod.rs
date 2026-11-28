//! Keyboard brightness control: the brightness keys (macOS) or a global shortcut
//! (Windows, Linux) change the brightness of the display under the mouse pointer.
//!
//! - **macOS**: the real brightness keys are intercepted with a CoreGraphics event tap
//!   and swallowed, so the system's own brightness change doesn't also happen. This needs
//!   the Accessibility permission, which the user grants once.
//! - **Windows**: laptop brightness keys are handled by firmware and never reach
//!   applications, so a global shortcut is used instead: Ctrl+Alt+PageUp / PageDown.
//! - **Linux**: the desktop environment owns the brightness keys (and Wayland lets no other
//!   app grab keys), so the same global shortcut is used; it works on X11 sessions.
//!
//! No key presses are recorded or sent anywhere: the tap only looks at brightness keys and
//! passes every other event through untouched.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{is_trusted, request_permission};

#[cfg(any(target_os = "windows", target_os = "linux"))]
mod shortcut;

/// Brightness change per key press, in percent.
pub const STEP: i8 = 5;
/// With Shift+Option (macOS), like the system's fine-grained steps.
#[cfg(target_os = "macos")]
pub const FINE_STEP: i8 = 1;

/// One brightness key press.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyPress {
    pub delta: i8,
    /// The display the platform already resolved from the pointer position (macOS);
    /// `None` means "the display under the mouse pointer", resolved by the caller.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub display: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Keys are being handled.
    Active,
    /// macOS: waiting for the Accessibility permission.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    NeedsPermission,
    /// Could not be set up (e.g. a Wayland session, or the shortcut is taken).
    Unavailable,
}

/// The shortcut shown in the menu on platforms without real brightness-key support.
pub const SHORTCUT_LABEL: Option<&str> = if cfg!(target_os = "macos") {
    None
} else {
    Some("Ctrl+Alt+PgUp / PgDn")
};

/// Owns whatever keeps the key handling alive (event tap or registered shortcuts).
pub struct Keys {
    #[cfg(target_os = "macos")]
    _inner: Option<macos::Tap>,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    _inner: Option<shortcut::Shortcuts>,
    pub status: Status,
}

impl Keys {
    /// Starts key handling; `on_key` runs on the UI thread for every press.
    pub fn start(on_key: impl Fn(KeyPress) + Send + Sync + 'static) -> Self {
        #[cfg(target_os = "macos")]
        {
            if !macos::is_trusted() {
                return Self {
                    _inner: None,
                    status: Status::NeedsPermission,
                };
            }
            match macos::Tap::install(on_key) {
                Ok(tap) => Self {
                    _inner: Some(tap),
                    status: Status::Active,
                },
                Err(e) => {
                    log::warn!("brightness keys unavailable: {e:#}");
                    Self {
                        _inner: None,
                        status: Status::Unavailable,
                    }
                }
            }
        }
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        {
            match shortcut::Shortcuts::register(on_key) {
                Ok(s) => Self {
                    _inner: Some(s),
                    status: Status::Active,
                },
                Err(e) => {
                    log::warn!("brightness shortcut unavailable: {e:#}");
                    Self {
                        _inner: None,
                        status: Status::Unavailable,
                    }
                }
            }
        }
    }
}
