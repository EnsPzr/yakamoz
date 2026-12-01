//! The Yakamoz mark — "Ay Kaydırıcı": a crescent moon above a brightness slider.
//!
//! Drawn in code with tiny-skia, so the tray icon, the panel header and the exported app
//! icons (`--export-icons`, see `scripts/make-icons.sh`) always come from one source.
//! Geometry lives in a 100×100 design space; `assets/logo.svg` is the same drawing.

use tiny_skia::{
    Color, FillRule, GradientStop, LinearGradient, Mask, Paint, Path, PathBuilder, Pixmap, Point,
    Shader, SpreadMode, Stroke, Transform,
};

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    rgba(r, g, b, 255)
}

const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    // SAFETY: every component is in 0.0..=1.0, the only requirement of this constructor.
    unsafe {
        Color::from_rgba_unchecked(
            r as f32 / 255.0,
            g as f32 / 255.0,
            b as f32 / 255.0,
            a as f32 / 255.0,
        )
    }
}

const NIGHT_TOP: Color = rgb(0x22, 0x30, 0x4A);
const NIGHT_BOTTOM: Color = rgb(0x0B, 0x10, 0x19);
const GOLD_LIGHT: Color = rgb(0xFC, 0xEB, 0xB0);
const GOLD_DEEP: Color = rgb(0xE8, 0xAE, 0x48);
const TRACK: Color = rgb(0x2C, 0x36, 0x50);
const KNOB: Color = rgb(0xFF, 0xFF, 0xFF);
const KNOB_SHADOW: Color = rgba(0, 0, 0, 90);

/// The full-colour app icon (night-blue rounded square), drawn into the square
/// `(x, y, size)` of `pm` (pixels).
pub fn draw_app_icon(pm: &mut Pixmap, x: f32, y: f32, size: f32) {
    let tf = Transform::from_translate(x, y).pre_scale(size / 100.0, size / 100.0);

    if let Some(bg) = rounded_rect(0.0, 0.0, 100.0, 100.0, 22.5) {
        let shader = vertical(NIGHT_TOP, NIGHT_BOTTOM, 0.0, 100.0);
        pm.fill_path(&bg, &paint(shader), FillRule::Winding, tf, None);
    }

    crescent(
        pm,
        tf.pre_translate(50.0, 33.0)
            .pre_scale(0.8, 0.8)
            .pre_translate(-50.0, -40.0),
        &paint(vertical(GOLD_LIGHT, GOLD_DEEP, 18.0, 62.0)),
    );

    stroke_line(
        pm,
        tf,
        20.0,
        74.0,
        80.0,
        &paint(Shader::SolidColor(TRACK)),
        7.0,
    );
    let gold_h = LinearGradient::new(
        Point::from_xy(20.0, 0.0),
        Point::from_xy(60.0, 0.0),
        vec![
            GradientStop::new(0.0, GOLD_DEEP),
            GradientStop::new(1.0, GOLD_LIGHT),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    )
    .unwrap_or(Shader::SolidColor(GOLD_LIGHT));
    stroke_line(pm, tf, 20.0, 74.0, 60.0, &paint(gold_h), 7.0);

    circle(pm, tf, 60.0, 74.0, 9.5, KNOB_SHADOW);
    circle(pm, tf, 60.0, 73.0, 8.5, KNOB);
}

/// The single-colour version for the macOS menu bar (a "template" image the system
/// recolours for light and dark mode), drawn with `color` into `(x, y, size)`.
pub fn draw_template(pm: &mut Pixmap, x: f32, y: f32, size: f32, color: Color) {
    let tf = Transform::from_translate(x, y).pre_scale(size / 100.0, size / 100.0);
    let solid = paint(Shader::SolidColor(color));
    let mut faded_color = color;
    faded_color.apply_opacity(0.45);
    let faded = paint(Shader::SolidColor(faded_color));

    crescent(
        pm,
        tf.pre_translate(50.0, 32.0)
            .pre_scale(0.95, 0.95)
            .pre_translate(-50.0, -40.0),
        &solid,
    );
    stroke_line(pm, tf, 12.0, 80.0, 88.0, &faded, 7.0);
    stroke_line(pm, tf, 12.0, 80.0, 58.0, &solid, 9.0);
    if let Some(p) = PathBuilder::from_circle(62.0, 80.0, 11.0) {
        pm.fill_path(&p, &solid, FillRule::Winding, tf, None);
    }
}

/// The full-colour tray mark for Windows and Linux: the crescent and slider fill the
/// whole square (no background tile), so the icon stays legible at 16–24 px.
/// `light` picks deeper tones for light taskbars and panels.
pub fn draw_tray(pm: &mut Pixmap, x: f32, y: f32, size: f32, light: bool) {
    let tf = Transform::from_translate(x, y).pre_scale(size / 100.0, size / 100.0);
    let (top, bottom) = if light {
        (rgb(0xE3, 0xA1, 0x36), rgb(0xA8, 0x68, 0x12))
    } else {
        (GOLD_LIGHT, GOLD_DEEP)
    };
    let track = if light {
        rgba(0, 0, 0, 60)
    } else {
        rgba(255, 255, 255, 70)
    };

    // Crescent: the design-space crescent (x 28..72, y 18..62) scaled up to the top 60 %.
    crescent(
        pm,
        tf.pre_translate(50.0, 30.0)
            .pre_scale(1.3, 1.3)
            .pre_translate(-50.0, -40.0),
        &paint(vertical(top, bottom, 4.0, 58.0)),
    );

    stroke_line(
        pm,
        tf,
        9.0,
        83.0,
        91.0,
        &paint(Shader::SolidColor(track)),
        11.0,
    );
    stroke_line(
        pm,
        tf,
        9.0,
        83.0,
        60.0,
        &paint(Shader::SolidColor(bottom)),
        13.0,
    );
    circle(
        pm,
        tf,
        62.0,
        83.0,
        14.5,
        if light {
            rgba(0, 0, 0, 150)
        } else {
            rgba(0, 0, 0, 110)
        },
    );
    circle(pm, tf, 62.0, 83.0, 12.0, KNOB);
}

/// Crescent in design space: the disc (50,40) r22 minus the disc (60,31) r19.
///
/// tiny-skia has no boolean path ops, so the outer disc is filled through a mask that
/// covers everything *except* the inner disc. Each edge is then anti-aliased exactly once,
/// which leaves no seam where the two circles cross.
fn crescent(pm: &mut Pixmap, tf: Transform, paint: &Paint) {
    let Some(outer) = PathBuilder::from_circle(50.0, 40.0, 22.0) else {
        return;
    };
    let mut pb = PathBuilder::new();
    pb.push_rect(tiny_skia::Rect::from_xywh(-1000.0, -1000.0, 3000.0, 3000.0).unwrap());
    pb.push_circle(60.0, 31.0, 19.0);
    let Some(not_inner) = pb.finish() else { return };
    let Some(mut clip) = Mask::new(pm.width(), pm.height()) else {
        return;
    };
    clip.fill_path(&not_inner, FillRule::EvenOdd, true, tf);
    pm.fill_path(&outer, paint, FillRule::Winding, tf, Some(&clip));
}

fn paint(shader: Shader<'static>) -> Paint<'static> {
    Paint {
        shader,
        anti_alias: true,
        ..Paint::default()
    }
}

fn vertical(top: Color, bottom: Color, y0: f32, y1: f32) -> Shader<'static> {
    LinearGradient::new(
        Point::from_xy(0.0, y0),
        Point::from_xy(0.0, y1),
        vec![GradientStop::new(0.0, top), GradientStop::new(1.0, bottom)],
        SpreadMode::Pad,
        Transform::identity(),
    )
    .unwrap_or(Shader::SolidColor(top))
}

fn circle(pm: &mut Pixmap, tf: Transform, x: f32, y: f32, r: f32, c: Color) {
    if let Some(p) = PathBuilder::from_circle(x, y, r) {
        pm.fill_path(
            &p,
            &paint(Shader::SolidColor(c)),
            FillRule::Winding,
            tf,
            None,
        );
    }
}

fn stroke_line(pm: &mut Pixmap, tf: Transform, x0: f32, y: f32, x1: f32, paint: &Paint, w: f32) {
    let mut pb = PathBuilder::new();
    pb.move_to(x0, y);
    pb.line_to(x1, y);
    if let Some(p) = pb.finish() {
        let stroke = Stroke {
            width: w,
            line_cap: tiny_skia::LineCap::Round,
            ..Stroke::default()
        };
        pm.stroke_path(&p, paint, &stroke, tf, None);
    }
}

/// A rounded rectangle (quadratic corners), shared with the panel's drawing code.
pub fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0);
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.quad_to(x + w, y, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.quad_to(x + w, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.quad_to(x, y + h, x, y + h - r);
    pb.line_to(x, y + r);
    pb.quad_to(x, y, x + r, y);
    pb.close();
    pb.finish()
}

/// Developer aid (`--features preview`): writes the app icon PNGs, the macOS menu bar
/// template, a `.iconset` folder for `iconutil` and a multi-size Windows `.ico`.
#[cfg(feature = "preview")]
pub fn export_icons(dir: &std::path::Path) -> anyhow::Result<()> {
    use std::fs;

    fs::create_dir_all(dir)?;
    let render = |size: u32, inset: f32| -> anyhow::Result<Pixmap> {
        let mut pm = Pixmap::new(size, size).ok_or_else(|| anyhow::anyhow!("pixmap"))?;
        let s = size as f32;
        draw_app_icon(&mut pm, s * inset, s * inset, s * (1.0 - 2.0 * inset));
        Ok(pm)
    };

    // Full-bleed icons for Linux, README, Windows.
    for size in [16, 24, 32, 48, 64, 128, 256, 512, 1024] {
        render(size, 0.0)?.save_png(dir.join(format!("yakamoz-{size}.png")))?;
    }

    // macOS: Apple's grid keeps the body at ~80 % of the canvas.
    let iconset = dir.join("yakamoz.iconset");
    fs::create_dir_all(&iconset)?;
    for base in [16u32, 32, 128, 256, 512] {
        for scale in [1u32, 2] {
            let px = base * scale;
            let name = if scale == 1 {
                format!("icon_{base}x{base}.png")
            } else {
                format!("icon_{base}x{base}@2x.png")
            };
            render(px, 0.0977)?.save_png(iconset.join(name))?;
        }
    }

    // Menu bar template, 1× and 2×.
    for size in [18u32, 36] {
        let mut pm = Pixmap::new(size, size).ok_or_else(|| anyhow::anyhow!("pixmap"))?;
        draw_template(&mut pm, 0.0, 0.0, size as f32, Color::BLACK);
        pm.save_png(dir.join(format!("tray-template-{size}.png")))?;
    }

    // Windows .ico: PNG-compressed entries (supported since Vista).
    let sizes = [16u32, 24, 32, 48, 64, 128, 256];
    let images: Vec<Vec<u8>> = sizes
        .iter()
        .map(|&s| Ok(render(s, 0.0)?.encode_png()?))
        .collect::<anyhow::Result<_>>()?;
    let mut ico = Vec::new();
    ico.extend_from_slice(&[0, 0, 1, 0]);
    ico.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * sizes.len() as u32;
    for (s, img) in sizes.iter().zip(&images) {
        let dim = if *s >= 256 { 0 } else { *s as u8 };
        ico.extend_from_slice(&[dim, dim, 0, 0]);
        ico.extend_from_slice(&1u16.to_le_bytes()); // planes
        ico.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
        ico.extend_from_slice(&(img.len() as u32).to_le_bytes());
        ico.extend_from_slice(&offset.to_le_bytes());
        offset += img.len() as u32;
    }
    for img in &images {
        ico.extend_from_slice(img);
    }
    fs::write(dir.join("yakamoz.ico"), ico)?;
    Ok(())
}
