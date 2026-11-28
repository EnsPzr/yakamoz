//! The brightness panel: layout, drawing and input, independent of any window.
//!
//! ```text
//! ┌──────────────────────────────────┐
//! │ ☾ Yakamoz                2 ekran │
//! │ ☼ Tüm ekranlar               %56 │
//! │ ━━━━━━━━━━━━━━━━●─────────────── │
//! │ ──────────────────────────────── │
//! │ ▭ Dahili ekran               %62 │
//! │ ━━━━━━━━━━━━━━━━━━●───────────── │
//! │ ▭ DELL U2720Q                %50 │
//! │ ━━━━━━━━━━━━━━━●──────────────── │
//! └──────────────────────────────────┘
//! ```
//!
//! All coordinates here are logical pixels; [`Ui::draw`] scales to the window's DPI.

use std::time::{Duration, Instant};

use tiny_skia::{
    Color, FillRule, GradientStop, LinearGradient, Paint, PathBuilder, Pixmap, Point, Rect,
    SpreadMode, Stroke, Transform,
};

use crate::{
    backend::Label,
    i18n::Strings,
    logo::rounded_rect,
    text::{Fonts, Weight},
    worker::{Command, Snapshot},
};

pub const WIDTH: f32 = 320.0;
const PAD: f32 = 16.0;
const HEADER_H: f32 = 46.0;
const ROW_H: f32 = 62.0;
const SEP_H: f32 = 10.0;
const BOTTOM: f32 = 10.0;
/// Footer with the Turkish flag. It has no text, so it looks the same in every language.
const FOOTER_H: f32 = 38.0;
/// The "Brightness keys" row above the footer.
const KEYS_H: f32 = 56.0;
const FLAG_H: f32 = 16.0;
/// Slider centre, relative to the top of its row.
const TRACK_Y: f32 = 42.0;
const TRACK_H: f32 = 6.0;
const KNOB_R: f32 = 8.0;
/// How far above/below a slider's centre line the pointer still counts as "on" it.
const HOVER_BAND: f32 = 16.0;
/// After the user moves a slider, ignore hardware read-backs for this long so the knob
/// doesn't jump back while slow DDC writes are still in flight.
const LOCAL_HOLD: Duration = Duration::from_millis(1500);

mod palette {
    use tiny_skia::Color;
    const fn rgb(r: u8, g: u8, b: u8) -> Color {
        // SAFETY: every component is in 0.0..=1.0, the only requirement of this constructor.
        unsafe {
            Color::from_rgba_unchecked(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
        }
    }
    pub const BG: Color = rgb(0x12, 0x17, 0x22);
    pub const BORDER: Color = rgb(0x2A, 0x32, 0x44);
    pub const SEP: Color = rgb(0x22, 0x29, 0x38);
    pub const TEXT: Color = rgb(0xE8, 0xEC, 0xF4);
    pub const MUTED: Color = rgb(0x86, 0x90, 0xA6);
    pub const ICON: Color = rgb(0x9A, 0xA4, 0xBA);
    pub const TRACK: Color = rgb(0x27, 0x2F, 0x42);
    pub const TRACK_HOVER: Color = rgb(0x30, 0x39, 0x4F);
    pub const GOLD_DEEP: Color = rgb(0xE2, 0xA8, 0x45);
    pub const GOLD: Color = rgb(0xF6, 0xD8, 0x7A);
    pub const SEA: Color = rgb(0x5B, 0xB8, 0xE8);
    pub const KNOB: Color = rgb(0xFF, 0xFF, 0xFF);
    pub const CAP: Color = rgb(0x1C, 0x22, 0x31);
    pub const CAP_EDGE: Color = rgb(0x3A, 0x44, 0x5A);
    pub const FLAG_RED: Color = rgb(0xE3, 0x0A, 0x17);
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Kind {
    All,
    /// A display, by its stable id.
    Display(String),
}

/// A keycap in the keyboard row.
enum Cap {
    Sun { big: bool },
    Text(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Glyph {
    All,
    Laptop,
    Monitor,
}

struct Row {
    kind: Kind,
    glyph: Glyph,
    name: String,
    value: Option<u8>,
    touched: Option<Instant>,
}

pub struct Ui {
    t: &'static Strings,
    fonts: Fonts,
    rows: Vec<Row>,
    /// `None` until the first scan finishes.
    loaded: bool,
    cursor: Option<(f32, f32)>,
    drag: Option<usize>,
    wheel_acc: f32,
    /// Keyboard brightness control; `None` hides its row (not available on this system).
    keys: Option<crate::keys::Status>,
}

impl Ui {
    pub fn new(t: &'static Strings) -> Self {
        Self {
            t,
            fonts: Fonts::load(),
            rows: Vec::new(),
            loaded: false,
            cursor: None,
            drag: None,
            wheel_acc: 0.0,
            keys: None,
        }
    }

    // ---------------------------------------------------------------- layout

    fn has_all(&self) -> bool {
        self.rows.first().is_some_and(|r| r.kind == Kind::All)
    }

    fn row_top(&self, i: usize) -> f32 {
        let sep = if self.has_all() && i >= 1 { SEP_H } else { 0.0 };
        HEADER_H + i as f32 * ROW_H + sep
    }

    /// Logical height of the panel for the current content.
    fn rows_bottom(&self) -> f32 {
        if self.rows.is_empty() {
            return HEADER_H + ROW_H + BOTTOM;
        }
        self.row_top(self.rows.len() - 1) + ROW_H + BOTTOM
    }

    fn content_bottom(&self) -> f32 {
        self.rows_bottom() + if self.keys.is_some() { KEYS_H } else { 0.0 }
    }

    pub fn height(&self) -> f32 {
        self.content_bottom() + FOOTER_H
    }

    fn track(&self, i: usize) -> (f32, f32, f32) {
        let x0 = PAD + KNOB_R / 2.0;
        let x1 = WIDTH - PAD - KNOB_R / 2.0;
        (x0, x1, self.row_top(i) + TRACK_Y)
    }

    fn row_at(&self, y: f32) -> Option<usize> {
        (0..self.rows.len()).find(|&i| {
            let top = self.row_top(i);
            y >= top && y < top + ROW_H
        })
    }

    fn value_at(&self, i: usize, x: f32) -> u8 {
        let (x0, x1, _) = self.track(i);
        (((x - x0) / (x1 - x0)).clamp(0.0, 1.0) * 100.0).round() as u8
    }

    // ---------------------------------------------------------------- state

    /// Applies a fresh hardware snapshot. Returns `true` if the panel height changed.
    pub fn set_snapshot(&mut self, snap: &Snapshot) -> bool {
        let before = self.height();
        let now = Instant::now();
        let mut rows: Vec<Row> = snap
            .iter()
            .map(|d| {
                let (glyph, name) = match &d.label {
                    Label::BuiltIn => (Glyph::Laptop, self.t.built_in.to_owned()),
                    Label::Named(n) => (Glyph::Monitor, n.clone()),
                };
                // Keep the locally chosen value while the user is (or just was) adjusting it.
                let kind = Kind::Display(d.id.clone());
                let old = self.rows.iter().find(|r| r.kind == kind);
                let held = old.filter(|r| {
                    r.name == name
                        && (self.drag.is_some() || r.touched.is_some_and(|t| now - t < LOCAL_HOLD))
                });
                Row {
                    kind,
                    glyph,
                    name,
                    value: held.map_or(d.brightness, |r| r.value),
                    touched: held.and_then(|r| r.touched),
                }
            })
            .collect();
        if rows.len() > 1 {
            rows.insert(
                0,
                Row {
                    kind: Kind::All,
                    glyph: Glyph::All,
                    name: self.t.all_displays.to_owned(),
                    value: None,
                    touched: None,
                },
            );
        }
        let drag_kind = self
            .drag
            .and_then(|i| self.rows.get(i))
            .map(|r| r.kind.clone());
        self.rows = rows;
        self.drag = drag_kind.and_then(|k| self.rows.iter().position(|r| r.kind == k));
        self.loaded = true;
        self.sync_all_row();
        (self.height() - before).abs() > f32::EPSILON
    }

    fn sync_all_row(&mut self) {
        if !self.has_all() {
            return;
        }
        let vals: Vec<u32> = self.rows[1..]
            .iter()
            .filter_map(|r| r.value.map(u32::from))
            .collect();
        self.rows[0].value = (!vals.is_empty())
            .then(|| (vals.iter().sum::<u32>() as f32 / vals.len() as f32).round() as u8);
    }

    fn set_value(&mut self, i: usize, value: u8) -> Option<Command> {
        let row = self.rows.get_mut(i)?;
        if row.value == Some(value) {
            return None;
        }
        let now = Instant::now();
        row.value = Some(value);
        row.touched = Some(now);
        match row.kind.clone() {
            Kind::Display(id) => {
                self.sync_all_row();
                Some(Command::Set { id, percent: value })
            }
            Kind::All => {
                for r in &mut self.rows[1..] {
                    r.value = Some(value);
                    r.touched = Some(now);
                }
                Some(Command::SetAll { percent: value })
            }
        }
    }

    // ---------------------------------------------------------------- input

    pub fn cursor_moved(&mut self, x: f32, y: f32) -> Option<Command> {
        self.cursor = Some((x, y));
        let i = self.drag?;
        let v = self.value_at(i, x);
        self.set_value(i, v)
    }

    pub fn cursor_left(&mut self) {
        if self.drag.is_none() {
            self.cursor = None;
        }
    }

    /// Mouse button pressed: grabbing anywhere on a row's slider band starts a drag and
    /// jumps the knob to the pointer.
    pub fn press(&mut self) -> Option<Command> {
        let (x, y) = self.cursor?;
        let i = self.row_at(y)?;
        self.rows[i].value?; // unreadable display: slider disabled
        let (_, _, cy) = self.track(i);
        if (y - cy).abs() > HOVER_BAND {
            return None;
        }
        self.drag = Some(i);
        let v = self.value_at(i, x);
        self.set_value(i, v)
    }

    pub fn release(&mut self) {
        self.drag = None;
    }

    /// Shows the keyboard row in the given state (`None` hides it). Returns `true` if the
    /// panel height changed.
    pub fn set_keys_status(&mut self, status: Option<crate::keys::Status>) -> bool {
        let had = self.keys.is_some();
        self.keys = status;
        had != self.keys.is_some()
    }

    /// Whether the pointer is on the keyboard row while it asks for permission (macOS):
    /// a click there should open the system's permission prompt.
    pub fn over_keys_permission(&self) -> bool {
        let Some((_, y)) = self.cursor else {
            return false;
        };
        let top = self.rows_bottom();
        self.keys == Some(crate::keys::Status::NeedsPermission) && y >= top && y < top + KEYS_H
    }

    /// The controllable displays: `(id, name, is_built_in)`.
    pub fn displays(&self) -> Vec<(String, String, bool)> {
        self.rows
            .iter()
            .filter_map(|r| match &r.kind {
                Kind::Display(id) => Some((id.clone(), r.name.clone(), r.glyph == Glyph::Laptop)),
                Kind::All => None,
            })
            .collect()
    }

    /// A brightness key press for display `id`: returns the command for the worker (if the
    /// value changes) and the new value to show, or `None` if the display isn't readable.
    pub fn step(&mut self, id: &str, delta: i8) -> Option<(Option<Command>, u8)> {
        let i = self
            .rows
            .iter()
            .position(|r| matches!(&r.kind, Kind::Display(d) if d == id))?;
        let current = self.rows[i].value?;
        let v = (i16::from(current) + i16::from(delta)).clamp(0, 100) as u8;
        Some((self.set_value(i, v), v))
    }

    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// Mouse wheel / trackpad over a row. `steps` is in "notches"; positive = brighter.
    pub fn wheel(&mut self, steps: f32) -> Option<Command> {
        let (_, y) = self.cursor?;
        let i = self.row_at(y)?;
        let current = self.rows[i].value?;
        self.wheel_acc += steps * 2.0; // 2 % per notch
        let whole = self.wheel_acc.trunc();
        if whole == 0.0 {
            return None;
        }
        self.wheel_acc -= whole;
        let v = (f32::from(current) + whole).clamp(0.0, 100.0) as u8;
        self.set_value(i, v)
    }

    // ---------------------------------------------------------------- drawing

    pub fn draw(&self, pm: &mut Pixmap, scale: f32) {
        let tf = Transform::from_scale(scale, scale);
        let h = self.height();
        pm.fill(palette::BG);

        // 1-px border.
        if let Some(r) = Rect::from_xywh(0.5, 0.5, WIDTH - 1.0, h - 1.0) {
            let path = PathBuilder::from_rect(r);
            pm.stroke_path(&path, &solid(palette::BORDER), &stroke(1.0), tf, None);
        }

        // Header: crescent + name on the left, display count on the right.
        // The app's mark, 22 px, vertically centred on the title.
        crate::logo::draw_app_icon(pm, PAD * scale, 13.0 * scale, 22.0 * scale);
        let fs = 15.0 * scale;
        self.fonts.draw(
            pm,
            Weight::SemiBold,
            "Yakamoz",
            fs,
            (PAD + 31.0) * scale,
            29.0 * scale,
            palette::TEXT,
        );
        if self.loaded && !self.rows.is_empty() {
            let n = self.rows.iter().filter(|r| r.kind != Kind::All).count();
            // A monitor glyph and the count: reads the same in every language, so no
            // per-language plural rules are needed.
            let label = n.to_string();
            let px = 12.5 * scale;
            let w = self.fonts.measure(Weight::SemiBold, &label, px);
            let text_x = (WIDTH - PAD) * scale - w;
            self.fonts.draw(
                pm,
                Weight::SemiBold,
                &label,
                px,
                text_x,
                29.0 * scale,
                palette::MUTED,
            );
            draw_glyph(
                pm,
                tf,
                Glyph::Monitor,
                text_x / scale - 24.0,
                16.5,
                palette::MUTED,
            );
        }

        self.draw_keys_row(pm, scale);
        self.draw_footer(pm, tf);

        if self.rows.is_empty() {
            let msg = if self.loaded {
                self.t.no_displays
            } else {
                self.t.searching
            };
            let px = 13.0 * scale;
            let msg = self
                .fonts
                .ellipsize(Weight::Medium, msg, px, (WIDTH - 2.0 * PAD) * scale);
            let w = self.fonts.measure(Weight::Medium, &msg, px);
            self.fonts.draw(
                pm,
                Weight::Medium,
                &msg,
                px,
                (WIDTH * scale - w) / 2.0,
                (HEADER_H + ROW_H / 2.0) * scale,
                palette::MUTED,
            );
            return;
        }

        if self.has_all() {
            let y = self.row_top(1) - SEP_H / 2.0;
            line(pm, tf, PAD, y, WIDTH - PAD, y, palette::SEP, 1.0);
        }

        let hover = self
            .drag
            .or_else(|| self.cursor.and_then(|(_, y)| self.row_at(y)));
        for (i, row) in self.rows.iter().enumerate() {
            self.draw_row(pm, scale, i, row, hover == Some(i));
        }
        if let Some((i, x, v)) = self.tooltip() {
            self.draw_tooltip(pm, scale, i, x, v);
        }
    }

    /// "Brightness keys" with the keys drawn as keycaps, and what they do.
    fn draw_keys_row(&self, pm: &mut Pixmap, scale: f32) {
        let Some(status) = self.keys else { return };
        let tf = Transform::from_scale(scale, scale);
        let top = self.rows_bottom();
        line(pm, tf, PAD, top, WIDTH - PAD, top, palette::SEP, 1.0);

        // Keycaps, right-aligned on the first line.
        let caps: &[Cap] = if cfg!(target_os = "macos") {
            &[Cap::Sun { big: false }, Cap::Sun { big: true }]
        } else {
            &[
                Cap::Text("Ctrl"),
                Cap::Text("Alt"),
                Cap::Text("PgUp"),
                Cap::Text("PgDn"),
            ]
        };
        let cap_px = 10.5;
        let widths: Vec<f32> = caps
            .iter()
            .map(|c| match c {
                Cap::Sun { .. } => 26.0,
                Cap::Text(s) => {
                    self.fonts.measure(Weight::SemiBold, s, cap_px * scale) / scale + 12.0
                }
            })
            .collect();
        let gap = 4.0;
        let total: f32 = widths.iter().sum::<f32>() + gap * (caps.len() as f32 - 1.0);
        let (cap_y, cap_h) = (top + 10.0, 20.0);
        let mut x = WIDTH - PAD - total;
        let caps_x = x;
        for (cap, w) in caps.iter().zip(&widths) {
            if let Some(p) = rounded_rect(x, cap_y, *w, cap_h, 4.0) {
                pm.fill_path(&p, &solid(palette::CAP), FillRule::Winding, tf, None);
                pm.stroke_path(&p, &solid(palette::CAP_EDGE), &stroke(1.0), tf, None);
            }
            match cap {
                Cap::Sun { big } => {
                    let k = if *big { 0.78 } else { 0.52 };
                    let t2 = tf
                        .pre_translate(x + w / 2.0, cap_y + cap_h / 2.0)
                        .pre_scale(k, k);
                    draw_glyph(pm, t2, Glyph::All, -9.25, -8.25, palette::TEXT);
                }
                Cap::Text(s) => {
                    let tw = self.fonts.measure(Weight::SemiBold, s, cap_px * scale);
                    self.fonts.draw(
                        pm,
                        Weight::SemiBold,
                        s,
                        cap_px * scale,
                        (x + w / 2.0) * scale - tw / 2.0,
                        (cap_y + 14.0) * scale,
                        palette::TEXT,
                    );
                }
            }
            x += w + gap;
        }

        // Label (left, first line) and what the keys do (second line).
        let px = 12.5 * scale;
        let label = self.fonts.ellipsize(
            Weight::Medium,
            self.t.brightness_keys,
            px,
            (caps_x - PAD - 8.0) * scale,
        );
        self.fonts.draw(
            pm,
            Weight::Medium,
            &label,
            px,
            PAD * scale,
            (top + 25.0) * scale,
            palette::TEXT,
        );
        let (hint, color) = match status {
            crate::keys::Status::NeedsPermission => (self.t.keys_permission, palette::GOLD),
            _ => (self.t.keys_hint, palette::MUTED),
        };
        let px = 11.5 * scale;
        let hint = self
            .fonts
            .ellipsize(Weight::Medium, hint, px, (WIDTH - 2.0 * PAD) * scale);
        self.fonts.draw(
            pm,
            Weight::Medium,
            &hint,
            px,
            PAD * scale,
            (top + 45.0) * scale,
            color,
        );
    }

    fn draw_footer(&self, pm: &mut Pixmap, tf: Transform) {
        let top = self.content_bottom();
        line(pm, tf, PAD, top, WIDTH - PAD, top, palette::SEP, 1.0);
        let w = FLAG_H * 1.5;
        draw_turkish_flag(
            pm,
            tf,
            (WIDTH - w) / 2.0,
            top + (FOOTER_H - FLAG_H) / 2.0,
            FLAG_H,
        );
    }

    /// The value bubble: while dragging it rides on the knob; while hovering a slider it
    /// follows the pointer and shows the value a click there would set.
    fn tooltip(&self) -> Option<(usize, f32, u8)> {
        if let Some(i) = self.drag {
            let v = self.rows.get(i)?.value?;
            let (x0, x1, _) = self.track(i);
            return Some((i, x0 + (x1 - x0) * f32::from(v) / 100.0, v));
        }
        let (x, y) = self.cursor?;
        let i = self.row_at(y)?;
        self.rows[i].value?;
        let (x0, x1, cy) = self.track(i);
        if (y - cy).abs() > HOVER_BAND || x < x0 - KNOB_R || x > x1 + KNOB_R {
            return None;
        }
        Some((i, x.clamp(x0, x1), self.value_at(i, x)))
    }

    fn draw_tooltip(&self, pm: &mut Pixmap, scale: f32, i: usize, x: f32, v: u8) {
        let tf = Transform::from_scale(scale, scale);
        let text = self.t.percent(v);
        let px = 12.0;
        let tw = self.fonts.measure(Weight::SemiBold, &text, px * scale) / scale;
        let (bw, bh) = (tw + 14.0, 20.0);
        let (_, _, cy) = self.track(i);
        let tip_y = cy - KNOB_R - 3.0; // the arrow's point, just above the knob
        let by = tip_y - 5.0 - bh;
        let bx = (x - bw / 2.0).clamp(4.0, WIDTH - 4.0 - bw);

        // Soft shadow, bubble, arrow.
        if let Some(p) = rounded_rect(bx, by + 1.5, bw, bh, 6.0) {
            pm.fill_path(
                &p,
                &solid(Color::from_rgba8(0, 0, 0, 80)),
                FillRule::Winding,
                tf,
                None,
            );
        }
        if let Some(p) = rounded_rect(bx, by, bw, bh, 6.0) {
            pm.fill_path(&p, &solid(palette::KNOB), FillRule::Winding, tf, None);
        }
        let ax = x.clamp(bx + 7.0, bx + bw - 7.0);
        let mut pb = PathBuilder::new();
        pb.move_to(ax - 5.0, by + bh - 0.5);
        pb.line_to(ax + 5.0, by + bh - 0.5);
        pb.line_to(ax, tip_y);
        pb.close();
        if let Some(p) = pb.finish() {
            pm.fill_path(&p, &solid(palette::KNOB), FillRule::Winding, tf, None);
        }
        self.fonts.draw(
            pm,
            Weight::SemiBold,
            &text,
            px * scale,
            (bx + (bw - tw) / 2.0) * scale,
            (by + 14.5) * scale,
            palette::BG,
        );
    }

    /// Developer aid for `--preview`: hover the second slider at 70 %.
    #[cfg(feature = "preview")]
    pub fn preview_hover(&mut self) {
        let i = 1.min(self.rows.len().saturating_sub(1));
        if self.rows.is_empty() {
            return;
        }
        let (x0, x1, cy) = self.track(i);
        self.cursor_moved(x0 + (x1 - x0) * 0.7, cy);
    }

    fn draw_row(&self, pm: &mut Pixmap, scale: f32, i: usize, row: &Row, hot: bool) {
        let tf = Transform::from_scale(scale, scale);
        let top = self.row_top(i);
        let baseline = top + 22.0;

        // Icon.
        draw_glyph(
            pm,
            tf,
            row.glyph,
            PAD,
            top + 10.0,
            if hot { palette::TEXT } else { palette::ICON },
        );

        // Value (right) and name (left, ellipsized to the remaining space).
        let px = 13.5 * scale;
        let (value_text, value_color) = match row.value {
            Some(v) => (self.t.percent(v), palette::GOLD),
            None => (self.t.unavailable.to_owned(), palette::MUTED),
        };
        let vw = self.fonts.measure(Weight::SemiBold, &value_text, px);
        let vx = (WIDTH - PAD) * scale - vw;
        self.fonts.draw(
            pm,
            Weight::SemiBold,
            &value_text,
            px,
            vx,
            baseline * scale,
            value_color,
        );
        let name_x = (PAD + 28.0) * scale;
        let name = self.fonts.ellipsize(
            if row.kind == Kind::All {
                Weight::SemiBold
            } else {
                Weight::Medium
            },
            &row.name,
            px,
            vx - name_x - 10.0 * scale,
        );
        self.fonts.draw(
            pm,
            if row.kind == Kind::All {
                Weight::SemiBold
            } else {
                Weight::Medium
            },
            &name,
            px,
            name_x,
            baseline * scale,
            palette::TEXT,
        );

        // Slider.
        let (x0, x1, cy) = self.track(i);
        let track_color = if hot {
            palette::TRACK_HOVER
        } else {
            palette::TRACK
        };
        pill(
            pm,
            tf,
            x0,
            cy - TRACK_H / 2.0,
            x1 - x0,
            TRACK_H,
            &solid(track_color),
        );
        let Some(v) = row.value else { return };
        let kx = x0 + (x1 - x0) * f32::from(v) / 100.0;
        if kx - x0 > 0.5 {
            let accent = if row.kind == Kind::All {
                (palette::SEA, palette::SEA)
            } else {
                (palette::GOLD_DEEP, palette::GOLD)
            };
            let shader = LinearGradient::new(
                Point::from_xy(x0, cy),
                Point::from_xy(x1.max(x0 + 1.0), cy),
                vec![
                    GradientStop::new(0.0, accent.0),
                    GradientStop::new(1.0, accent.1),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            )
            .unwrap_or(tiny_skia::Shader::SolidColor(accent.1));
            let paint = Paint {
                shader,
                anti_alias: true,
                ..Paint::default()
            };
            pill(pm, tf, x0, cy - TRACK_H / 2.0, kx - x0, TRACK_H, &paint);
        }
        let r = if hot { KNOB_R + 1.0 } else { KNOB_R };
        circle(
            pm,
            tf,
            kx,
            cy + 1.0,
            r + 1.5,
            Color::from_rgba8(0, 0, 0, 90),
        );
        circle(pm, tf, kx, cy, r, palette::KNOB);
    }
}

// -------------------------------------------------------------------- primitives

fn solid(c: Color) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(c);
    p.anti_alias = true;
    p
}

fn stroke(width: f32) -> Stroke {
    Stroke {
        width,
        line_cap: tiny_skia::LineCap::Round,
        line_join: tiny_skia::LineJoin::Round,
        ..Stroke::default()
    }
}

fn circle(pm: &mut Pixmap, tf: Transform, x: f32, y: f32, r: f32, c: Color) {
    if let Some(p) = PathBuilder::from_circle(x, y, r) {
        pm.fill_path(&p, &solid(c), FillRule::Winding, tf, None);
    }
}

#[allow(clippy::too_many_arguments)] // a drawing primitive; a struct would only add noise
fn line(pm: &mut Pixmap, tf: Transform, x0: f32, y0: f32, x1: f32, y1: f32, c: Color, w: f32) {
    let mut pb = PathBuilder::new();
    pb.move_to(x0, y0);
    pb.line_to(x1, y1);
    if let Some(p) = pb.finish() {
        pm.stroke_path(&p, &solid(c), &stroke(w), tf, None);
    }
}

fn pill(pm: &mut Pixmap, tf: Transform, x: f32, y: f32, w: f32, h: f32, paint: &Paint) {
    if let Some(p) = rounded_rect(x, y, w.max(h), h, h / 2.0) {
        pm.fill_path(&p, paint, FillRule::Winding, tf, None);
    }
}

/// The Turkish flag, with the proportions of the Turkish Flag Law (height G, width 1.5 G):
/// outer circle at 0.5 G from the hoist with diameter 0.5 G, inner circle offset 1/16 G
/// with diameter 0.4 G, and a star of circumscribed diameter 0.25 G pointing at the crescent.
fn draw_turkish_flag(pm: &mut Pixmap, tf: Transform, x: f32, y: f32, g: f32) {
    const RED: Color = palette::FLAG_RED;
    if let Some(p) = rounded_rect(x, y, g * 1.5, g, g * 0.12) {
        pm.fill_path(&p, &solid(RED), FillRule::Winding, tf, None);
    }
    let cy = y + g * 0.5;
    circle(pm, tf, x + g * 0.5, cy, g * 0.25, palette::KNOB);
    circle(pm, tf, x + g * 0.5625, cy, g * 0.2, RED);

    // Five-pointed star centred at 0.8805 G, one point aimed at the crescent (hoist side).
    let (sx, r_out) = (x + g * 0.8805, g * 0.125);
    let r_in = r_out * 0.381_966; // regular pentagram
    let mut pb = PathBuilder::new();
    for k in 0..10 {
        let a = std::f32::consts::PI + k as f32 * std::f32::consts::PI / 5.0;
        let r = if k % 2 == 0 { r_out } else { r_in };
        let (px, py) = (sx + r * a.cos(), cy + r * a.sin());
        if k == 0 {
            pb.move_to(px, py);
        } else {
            pb.line_to(px, py);
        }
    }
    pb.close();
    if let Some(p) = pb.finish() {
        pm.fill_path(&p, &solid(palette::KNOB), FillRule::Winding, tf, None);
    }
}

fn draw_glyph(pm: &mut Pixmap, tf: Transform, g: Glyph, x: f32, y: f32, c: Color) {
    let paint = solid(c);
    let st = stroke(1.5);
    match g {
        Glyph::Monitor => {
            if let Some(p) = rounded_rect(x + 0.75, y + 0.75, 17.0, 11.5, 2.0) {
                pm.stroke_path(&p, &paint, &st, tf, None);
            }
            line(pm, tf, x + 9.25, y + 12.5, x + 9.25, y + 15.0, c, 1.5);
            line(pm, tf, x + 5.5, y + 15.5, x + 13.0, y + 15.5, c, 1.5);
        }
        Glyph::Laptop => {
            if let Some(p) = rounded_rect(x + 2.5, y + 1.5, 13.5, 10.0, 1.75) {
                pm.stroke_path(&p, &paint, &st, tf, None);
            }
            line(pm, tf, x + 0.5, y + 14.5, x + 18.0, y + 14.5, c, 1.5);
        }
        Glyph::All => {
            // A small sun.
            let (cx, cy) = (x + 9.25, y + 8.25);
            circle(pm, tf, cx, cy, 3.4, c);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let (s, co) = a.sin_cos();
                line(
                    pm,
                    tf,
                    cx + co * 5.8,
                    cy + s * 5.8,
                    cx + co * 7.8,
                    cy + s * 7.8,
                    c,
                    1.5,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worker::DisplayState;

    fn snap(vals: &[Option<u8>]) -> Snapshot {
        vals.iter()
            .enumerate()
            .map(|(i, v)| DisplayState {
                id: format!("id{i}"),
                label: Label::Named(format!("M{i}")),
                brightness: *v,
            })
            .collect()
    }

    #[test]
    fn all_row_only_with_several_displays() {
        let mut ui = Ui::new(crate::i18n::strings());
        ui.set_snapshot(&snap(&[Some(40)]));
        assert!(!ui.has_all());
        ui.set_snapshot(&snap(&[Some(40), Some(60)]));
        assert!(ui.has_all());
        assert_eq!(ui.rows[0].value, Some(50));
    }

    #[test]
    fn dragging_sends_set_commands() {
        let mut ui = Ui::new(crate::i18n::strings());
        ui.set_snapshot(&snap(&[Some(10)]));
        let (x0, x1, cy) = ui.track(0);
        ui.cursor_moved(x1, cy);
        assert!(matches!(
            ui.press(),
            Some(Command::Set { percent: 100, .. })
        ));
        assert!(matches!(
            ui.cursor_moved(x0, cy),
            Some(Command::Set { percent: 0, .. })
        ));
        // Same value again → nothing to send.
        assert!(ui.cursor_moved(x0 - 50.0, cy).is_none());
        ui.release();
        assert!(ui.cursor_moved(x1, cy).is_none());
    }

    #[test]
    fn wheel_steps_and_clamps() {
        let mut ui = Ui::new(crate::i18n::strings());
        ui.set_snapshot(&snap(&[Some(99)]));
        let (x0, _, cy) = ui.track(0);
        ui.cursor_moved(x0, cy);
        assert!(matches!(
            ui.wheel(1.0),
            Some(Command::Set { percent: 100, .. })
        ));
        assert!(ui.wheel(1.0).is_none());
        assert!(matches!(
            ui.wheel(-1.0),
            Some(Command::Set { percent: 98, .. })
        ));
    }

    #[test]
    fn hover_tooltip_shows_value_under_pointer() {
        let mut ui = Ui::new(crate::i18n::strings());
        ui.set_snapshot(&snap(&[Some(10)]));
        let (x0, x1, cy) = ui.track(0);
        ui.cursor_moved(x0 + (x1 - x0) * 0.25, cy);
        assert_eq!(ui.tooltip().map(|(_, _, v)| v), Some(25));
        // Over the name, not the slider: no bubble.
        ui.cursor_moved(x0 + 10.0, cy - 30.0);
        assert!(ui.tooltip().is_none());
        // While dragging, the bubble shows the knob's value wherever the pointer is.
        ui.cursor_moved(x1, cy);
        ui.press();
        ui.cursor_moved(x1, cy - 200.0);
        assert_eq!(ui.tooltip().map(|(_, _, v)| v), Some(100));
    }

    #[test]
    fn rows_follow_ids_when_displays_are_added() {
        let mut ui = Ui::new(crate::i18n::strings());
        ui.set_snapshot(&snap(&[Some(10)]));
        let (_, x1, cy) = ui.track(0);
        ui.cursor_moved(x1, cy);
        ui.press();
        ui.release();
        // A second monitor appears: the first keeps its (locally held) value, an
        // "All displays" row is added, and commands still target the right id.
        let mut two = snap(&[Some(10), Some(70)]);
        two.swap(0, 1);
        ui.set_snapshot(&two);
        assert!(ui.has_all());
        let first = ui
            .rows
            .iter()
            .find(|r| r.kind == Kind::Display("id0".into()));
        assert_eq!(first.and_then(|r| r.value), Some(100));
        let (x0, _, cy) = ui.track(1); // row 1 is now "id1"
        ui.cursor_moved(x0, cy);
        assert_eq!(
            ui.press(),
            Some(Command::Set {
                id: "id1".into(),
                percent: 0
            })
        );
    }

    #[test]
    fn local_value_survives_stale_snapshot() {
        let mut ui = Ui::new(crate::i18n::strings());
        ui.set_snapshot(&snap(&[Some(10)]));
        let (_, x1, cy) = ui.track(0);
        ui.cursor_moved(x1, cy);
        ui.press();
        ui.release();
        ui.set_snapshot(&snap(&[Some(10)])); // hardware hasn't caught up yet
        assert_eq!(ui.rows[0].value, Some(100));
    }
}
