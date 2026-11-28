//! The on-screen indicator shown in the middle of a display when its brightness changes
//! from the keyboard: the app icon, the new percentage and a level bar.
//!
//! It never takes focus and lets mouse clicks pass through; it hides itself shortly after
//! the last key press.

use std::{
    num::NonZeroU32,
    rc::Rc,
    time::{Duration, Instant},
};

use softbuffer::{Context, Surface};
use tao::{
    dpi::{PhysicalPosition, PhysicalSize},
    event_loop::EventLoopWindowTarget,
    monitor::MonitorHandle,
    window::{Window, WindowBuilder, WindowId},
};
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Rect, Shader, Stroke, Transform};

use crate::{
    i18n::Strings,
    logo::{self, rounded_rect},
    text::{Fonts, Weight},
};

/// Logical size of the indicator (it is square).
const SIZE: f64 = 200.0;
const VISIBLE_FOR: Duration = Duration::from_millis(1400);

pub struct Osd {
    window: Rc<Window>,
    surface: Surface<Rc<Window>, Rc<Window>>,
    _context: Context<Rc<Window>>,
    fonts: Fonts,
    t: &'static Strings,
    value: u8,
    hide_at: Option<Instant>,
}

impl Osd {
    pub fn new<T: 'static>(
        target: &EventLoopWindowTarget<T>,
        t: &'static Strings,
    ) -> anyhow::Result<Self> {
        let builder = WindowBuilder::new()
            .with_title("Yakamoz")
            .with_decorations(false)
            .with_resizable(false)
            .with_always_on_top(true)
            .with_visible(false)
            .with_focused(false)
            .with_focusable(false)
            .with_visible_on_all_workspaces(true)
            .with_inner_size(tao::dpi::LogicalSize::new(SIZE, SIZE));
        #[cfg(target_os = "windows")]
        let builder = {
            use tao::platform::windows::WindowBuilderExtWindows;
            builder.with_skip_taskbar(true)
        };
        #[cfg(target_os = "linux")]
        let builder = {
            use tao::platform::unix::WindowBuilderExtUnix;
            builder.with_skip_taskbar(true)
        };
        let window = Rc::new(builder.build(target)?);
        let _ = window.set_ignore_cursor_events(true);
        let context = Context::new(Rc::clone(&window)).map_err(|e| anyhow::anyhow!("{e}"))?;
        let surface =
            Surface::new(&context, Rc::clone(&window)).map_err(|e| anyhow::anyhow!("{e}"))?;
        Ok(Self {
            window,
            surface,
            _context: context,
            fonts: Fonts::load(),
            t,
            value: 0,
            hide_at: None,
        })
    }

    pub fn id(&self) -> WindowId {
        self.window.id()
    }

    /// Shows `value` in the middle of `monitor` (or of the primary monitor).
    pub fn show(&mut self, monitor: Option<&MonitorHandle>, value: u8) {
        self.value = value;
        let monitor = monitor.cloned().or_else(|| self.window.primary_monitor());
        if let Some(m) = monitor {
            let scale = m.scale_factor();
            let side = (SIZE * scale).round();
            let (p, s) = (m.position(), m.size());
            let x = f64::from(p.x) + (f64::from(s.width) - side) / 2.0;
            let y = f64::from(p.y) + (f64::from(s.height) - side) / 2.0;
            self.window
                .set_outer_position(PhysicalPosition::new(x.round(), y.round()));
            self.window
                .set_inner_size(PhysicalSize::new(side as u32, side as u32));
        }
        if self.hide_at.is_none() {
            self.window.set_visible(true);
        }
        self.hide_at = Some(Instant::now() + VISIBLE_FOR);
        self.window.request_redraw();
    }

    /// When the indicator next needs attention (its hide deadline), if it is showing.
    pub fn deadline(&self) -> Option<Instant> {
        self.hide_at
    }

    /// Hides the indicator once its time is up.
    pub fn tick(&mut self, now: Instant) {
        if self.hide_at.is_some_and(|t| now >= t) {
            self.hide_at = None;
            self.window.set_visible(false);
        }
    }

    pub fn redraw(&mut self) {
        if self.hide_at.is_none() {
            return;
        }
        let size = self.window.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return;
        };
        let Some(mut pm) = Pixmap::new(w.get(), h.get()) else {
            return;
        };
        // Derive the scale from the actual size, so it is right even before the window
        // has caught up with a move to a monitor of another DPI.
        draw(
            &mut pm,
            &self.fonts,
            self.t,
            self.value,
            size.width as f32 / SIZE as f32,
        );

        if self.surface.resize(w, h).is_err() {
            return;
        }
        let Ok(mut buf) = self.surface.buffer_mut() else {
            return;
        };
        for (dst, px) in buf.iter_mut().zip(pm.pixels()) {
            *dst =
                (u32::from(px.red()) << 16) | (u32::from(px.green()) << 8) | u32::from(px.blue());
        }
        let _ = buf.present();
    }
}

/// Draws the indicator at `scale` (physical pixels per logical pixel).
pub fn draw(pm: &mut Pixmap, fonts: &Fonts, t: &Strings, value: u8, scale: f32) {
    let s = SIZE as f32;
    let tf = Transform::from_scale(scale, scale);
    pm.fill(Color::from_rgba8(0x12, 0x17, 0x22, 0xFF));
    if let Some(r) = Rect::from_xywh(0.5, 0.5, s - 1.0, s - 1.0) {
        let mut paint = Paint::default();
        paint.set_color(Color::from_rgba8(0x2A, 0x32, 0x44, 0xFF));
        pm.stroke_path(
            &PathBuilder::from_rect(r),
            &paint,
            &Stroke::default(),
            tf,
            None,
        );
    }

    // App icon.
    let icon = 72.0;
    logo::draw_app_icon(pm, (s - icon) / 2.0 * scale, 26.0 * scale, icon * scale);

    // Percentage.
    let text = t.percent(value);
    let px = 30.0 * scale;
    let w = fonts.measure(Weight::SemiBold, &text, px);
    fonts.draw(
        pm,
        Weight::SemiBold,
        &text,
        px,
        (s * scale - w) / 2.0,
        143.0 * scale,
        Color::from_rgba8(0xE8, 0xEC, 0xF4, 0xFF),
    );

    // Level bar.
    let (x0, x1, y, h) = (30.0, s - 30.0, 164.0, 6.0);
    let pill = |pm: &mut Pixmap, w: f32, c: Color| {
        if let Some(p) = rounded_rect(x0, y, w.max(h), h, h / 2.0) {
            let paint = Paint {
                shader: Shader::SolidColor(c),
                anti_alias: true,
                ..Paint::default()
            };
            pm.fill_path(&p, &paint, FillRule::Winding, tf, None);
        }
    };
    pill(pm, x1 - x0, Color::from_rgba8(0x27, 0x2F, 0x42, 0xFF));
    if value > 0 {
        pill(
            pm,
            (x1 - x0) * f32::from(value) / 100.0,
            Color::from_rgba8(0xF6, 0xD8, 0x7A, 0xFF),
        );
    }
}
