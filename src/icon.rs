//! Tray icon pixels, rendered from the Yakamoz mark in [`crate::logo`].

use tiny_skia::{Color, Pixmap};

/// Returns RGBA pixels for a `size`×`size` tray icon.
///
/// With `template = true` it is the single-colour mark (black + alpha), which macOS
/// recolours for light and dark menu bars. Otherwise it is the full-colour tray mark,
/// in deeper tones when the Windows taskbar uses the light theme.
pub fn rgba(size: u32, template: bool) -> Vec<u8> {
    let Some(mut pm) = Pixmap::new(size, size) else {
        return vec![0; (size * size * 4) as usize];
    };
    let s = size as f32;
    if template {
        crate::logo::draw_template(&mut pm, 0.0, 0.0, s, Color::BLACK);
    } else {
        crate::logo::draw_tray(&mut pm, 0.0, 0.0, s, light_taskbar());
    }
    // tiny-skia stores premultiplied RGBA; tray-icon wants straight alpha.
    pm.pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect()
}

/// The tray icon's edge in pixels: Windows' small-icon size at the system DPI (16 px at
/// 100 %, 24 px at 150 %, …) so the shell never has to rescale it.
#[cfg(target_os = "windows")]
pub fn tray_size() -> u32 {
    use windows::Win32::UI::HiDpi::{GetDpiForSystem, GetSystemMetricsForDpi};
    use windows::Win32::UI::WindowsAndMessaging::SM_CXSMICON;
    // SAFETY: plain queries that take and return integers.
    let px = unsafe { GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForSystem()) };
    if px > 0 {
        (px as u32).clamp(16, 64)
    } else {
        32
    }
}

/// The tray icon's edge in pixels (macOS and Linux scale a 64 px image down cleanly).
#[cfg(not(target_os = "windows"))]
pub fn tray_size() -> u32 {
    64
}

/// Whether the Windows taskbar uses the light theme.
#[cfg(target_os = "windows")]
pub fn light_taskbar() -> bool {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    use windows::core::w;
    let mut value: u32 = 0;
    let mut len = std::mem::size_of::<u32>() as u32;
    // SAFETY: `value` and `len` outlive the call and `len` is the size of `value`.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(std::ptr::from_mut(&mut value).cast()),
            Some(&mut len),
        )
    };
    status.is_ok() && value == 1
}

/// Linux panels are assumed dark (GNOME, KDE and most themes default to it).
#[cfg(not(target_os = "windows"))]
pub fn light_taskbar() -> bool {
    false
}

#[cfg(test)]
mod tests {
    #[test]
    fn has_opaque_and_transparent_pixels() {
        for template in [true, false] {
            let px = super::rgba(64, template);
            assert_eq!(px.len(), 64 * 64 * 4);
            let alphas: Vec<u8> = px.chunks(4).map(|p| p[3]).collect();
            assert!(alphas.contains(&255), "template={template}");
            assert!(alphas.contains(&0), "template={template}");
        }
    }
}
