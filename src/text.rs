//! Minimal text rendering: Inter (SIL OFL, bundled) rasterized with fontdue and blended
//! straight into a tiny-skia pixmap. Glyphs are cached per font, character and pixel size.

use std::{cell::RefCell, collections::HashMap};

use fontdue::{Font, FontSettings, Metrics};
use tiny_skia::{Color, Pixmap};

static MEDIUM: &[u8] = include_bytes!("../assets/fonts/Inter-Medium.ttf");
static SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weight {
    Medium,
    SemiBold,
}

/// Rasterized glyphs keyed by (weight, character, pixel size as bits).
type GlyphCache = HashMap<(Weight, char, u32), (Metrics, Vec<u8>)>;

pub struct Fonts {
    medium: Font,
    semibold: Font,
    cache: RefCell<GlyphCache>,
}

impl Fonts {
    pub fn load() -> Self {
        let load = |bytes| Font::from_bytes(bytes, FontSettings::default()).expect("bundled font");
        Self {
            medium: load(MEDIUM),
            semibold: load(SEMIBOLD),
            cache: RefCell::default(),
        }
    }

    fn font(&self, w: Weight) -> &Font {
        match w {
            Weight::Medium => &self.medium,
            Weight::SemiBold => &self.semibold,
        }
    }

    /// The first character of `text` that one of the bundled fonts cannot draw, if any.
    #[cfg(test)]
    pub fn missing_glyph(&self, text: &str) -> Option<char> {
        text.chars().find(|&c| {
            c != ' '
                && (self.medium.lookup_glyph_index(c) == 0
                    || self.semibold.lookup_glyph_index(c) == 0)
        })
    }

    /// Width of `text` in pixels at size `px`.
    pub fn measure(&self, w: Weight, text: &str, px: f32) -> f32 {
        let font = self.font(w);
        let mut width = 0.0;
        let mut prev = None;
        for c in text.chars() {
            if let Some(p) = prev {
                width += font.horizontal_kern(p, c, px).unwrap_or(0.0);
            }
            width += font.metrics(c, px).advance_width;
            prev = Some(c);
        }
        width
    }

    /// Shortens `text` with an ellipsis so it fits in `max` pixels.
    pub fn ellipsize(&self, w: Weight, text: &str, px: f32, max: f32) -> String {
        if self.measure(w, text, px) <= max {
            return text.to_owned();
        }
        let mut chars: Vec<char> = text.chars().collect();
        while !chars.is_empty() {
            chars.pop();
            let candidate: String = chars.iter().collect::<String>().trim_end().to_owned() + "…";
            if self.measure(w, &candidate, px) <= max {
                return candidate;
            }
        }
        "…".to_owned()
    }

    /// Draws `text` with its baseline at `(x, baseline)` (pixels).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        pixmap: &mut Pixmap,
        w: Weight,
        text: &str,
        px: f32,
        x: f32,
        baseline: f32,
        color: Color,
    ) {
        let font = self.font(w);
        let mut cache = self.cache.borrow_mut();
        let mut pen = x;
        let mut prev = None;
        for c in text.chars() {
            if let Some(p) = prev {
                pen += font.horizontal_kern(p, c, px).unwrap_or(0.0);
            }
            let (m, bitmap) = cache
                .entry((w, c, px.to_bits()))
                .or_insert_with(|| font.rasterize(c, px));
            let left = (pen + m.xmin as f32).round() as i32;
            let top = (baseline - (m.height as i32 + m.ymin) as f32).round() as i32;
            blend_coverage(pixmap, bitmap, m.width, m.height, left, top, color);
            pen += m.advance_width;
            prev = Some(c);
        }
    }
}

fn blend_coverage(
    pixmap: &mut Pixmap,
    coverage: &[u8],
    w: usize,
    h: usize,
    left: i32,
    top: i32,
    color: Color,
) {
    let (pw, ph) = (pixmap.width() as i32, pixmap.height() as i32);
    let c = color.to_color_u8();
    let (sr, sg, sb, sa) = (
        u32::from(c.red()),
        u32::from(c.green()),
        u32::from(c.blue()),
        u32::from(c.alpha()),
    );
    let data = pixmap.data_mut();
    for gy in 0..h as i32 {
        let y = top + gy;
        if y < 0 || y >= ph {
            continue;
        }
        for gx in 0..w as i32 {
            let x = left + gx;
            if x < 0 || x >= pw {
                continue;
            }
            let cov = u32::from(coverage[(gy as usize) * w + gx as usize]);
            if cov == 0 {
                continue;
            }
            let a = cov * sa / 255;
            let i = ((y * pw + x) * 4) as usize;
            // Premultiplied "source over".
            let inv = 255 - a;
            data[i] = ((sr * a + u32::from(data[i]) * inv) / 255) as u8;
            data[i + 1] = ((sg * a + u32::from(data[i + 1]) * inv) / 255) as u8;
            data[i + 2] = ((sb * a + u32::from(data[i + 2]) * inv) / 255) as u8;
            data[i + 3] = (a + u32::from(data[i + 3]) * inv / 255) as u8;
        }
    }
}
