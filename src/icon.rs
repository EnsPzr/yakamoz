//! Tray icon pixels, rendered from the Yakamoz mark in [`crate::logo`].

use tiny_skia::{Color, Pixmap};

/// Returns RGBA pixels for a `size`×`size` tray icon.
///
/// With `template = true` it is the single-colour mark (black + alpha), which macOS
/// recolours for light and dark menu bars. Otherwise it is the full-colour app icon,
/// which reads on both light and dark Windows taskbars and Linux panels.
pub fn rgba(size: u32, template: bool) -> Vec<u8> {
    let Some(mut pm) = Pixmap::new(size, size) else {
        return vec![0; (size * size * 4) as usize];
    };
    let s = size as f32;
    if template {
        crate::logo::draw_template(&mut pm, 0.0, 0.0, s, Color::BLACK);
    } else {
        // A hair of padding so the rounded corners aren't clipped by the tray.
        crate::logo::draw_app_icon(&mut pm, s * 0.03, s * 0.03, s * 0.94);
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
