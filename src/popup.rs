//! The borderless panel window that hosts [`Ui`], drawn on the CPU with softbuffer.

use std::{
    num::NonZeroU32,
    rc::Rc,
    time::{Duration, Instant},
};

use softbuffer::{Context, Surface};
use tao::{
    dpi::{LogicalSize, PhysicalPosition},
    event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::EventLoopWindowTarget,
    keyboard::Key,
    window::{Window, WindowBuilder, WindowId},
};
use tiny_skia::Pixmap;

use crate::{
    ui::{self, Ui},
    worker::{Command, Snapshot},
};

/// Gap between the tray icon and the panel, in logical pixels.
const GAP: f64 = 6.0;
/// A click on the tray icon right after the panel closed (because that very click took
/// focus away) must not reopen it.
const REOPEN_GUARD: Duration = Duration::from_millis(300);

/// What the panel asks the app to do.
pub enum PanelEvent {
    /// A brightness change for the display worker.
    Command(Command),
    /// The user clicked "allow" on the keyboard row (macOS Accessibility permission).
    AllowKeys,
}

/// Where the tray icon is on screen (physical pixels), when the platform tells us.
#[derive(Clone, Copy, Debug)]
pub struct Anchor {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

pub struct Popup {
    window: Rc<Window>,
    surface: Surface<Rc<Window>, Rc<Window>>,
    _context: Context<Rc<Window>>,
    pub ui: Ui,
    visible: bool,
    hidden_at: Option<Instant>,
    anchor: Option<Anchor>,
}

impl Popup {
    pub fn new<T: 'static>(target: &EventLoopWindowTarget<T>, ui: Ui) -> anyhow::Result<Self> {
        let builder = WindowBuilder::new()
            .with_title("Yakamoz")
            .with_decorations(false)
            .with_resizable(false)
            .with_always_on_top(true)
            .with_visible(false)
            .with_inner_size(LogicalSize::new(
                f64::from(ui::WIDTH),
                f64::from(ui.height()),
            ));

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
        let context = Context::new(Rc::clone(&window)).map_err(|e| anyhow::anyhow!("{e}"))?;
        let surface =
            Surface::new(&context, Rc::clone(&window)).map_err(|e| anyhow::anyhow!("{e}"))?;
        Ok(Self {
            window,
            surface,
            _context: context,
            ui,
            visible: false,
            hidden_at: None,
            anchor: None,
        })
    }

    pub fn id(&self) -> WindowId {
        self.window.id()
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    /// Shows the panel next to the tray icon, or hides it if it is already open.
    /// Returns `true` if the panel is now visible.
    pub fn toggle(&mut self, anchor: Option<Anchor>) -> bool {
        if self.visible {
            self.hide();
            return false;
        }
        if self.hidden_at.is_some_and(|t| t.elapsed() < REOPEN_GUARD) {
            return false;
        }
        self.show(anchor);
        true
    }

    pub fn show(&mut self, anchor: Option<Anchor>) {
        self.anchor = anchor.or(self.anchor);
        self.place();
        self.window.set_visible(true);
        self.window.set_focus();
        self.visible = true;
        self.window.request_redraw();
    }

    pub fn hide(&mut self) {
        if self.visible {
            self.ui.release();
            self.ui.cursor_left();
            self.window.set_visible(false);
            self.visible = false;
            self.hidden_at = Some(Instant::now());
        }
    }

    /// Re-renders after a change made outside the panel (e.g. a brightness key).
    pub fn refresh(&self) {
        if self.visible {
            self.window.request_redraw();
        }
    }

    pub fn set_keys_status(&mut self, status: Option<crate::keys::Status>) {
        if self.ui.set_keys_status(status) && self.visible {
            self.place();
        }
        self.refresh();
    }

    pub fn set_snapshot(&mut self, snap: &Snapshot) {
        let resized = self.ui.set_snapshot(snap);
        if resized && self.visible {
            self.place();
        }
        if self.visible {
            self.window.request_redraw();
        }
    }

    /// Sizes the window for the current content and positions it by the tray icon.
    fn place(&self) {
        let (lw, lh) = (f64::from(ui::WIDTH), f64::from(self.ui.height()));

        // Find the monitor the icon is on (or the window's / primary monitor).
        let monitors: Vec<_> = self.window.available_monitors().collect();
        let point = self.anchor.map(|a| (a.x + a.w / 2.0, a.y + a.h / 2.0));
        let monitor = point
            .and_then(|(px, py)| {
                monitors.iter().find(|m| {
                    let (p, s) = (m.position(), m.size());
                    px >= f64::from(p.x)
                        && px < f64::from(p.x) + f64::from(s.width)
                        && py >= f64::from(p.y)
                        && py < f64::from(p.y) + f64::from(s.height)
                })
            })
            .cloned()
            .or_else(|| self.window.primary_monitor())
            .or_else(|| monitors.first().cloned());

        let scale = monitor
            .as_ref()
            .map_or(self.window.scale_factor(), |m| m.scale_factor());
        self.window.set_inner_size(LogicalSize::new(lw, lh));
        let (w, h, gap) = (lw * scale, lh * scale, GAP * scale);

        let Some(m) = monitor else { return };
        let (mx, my) = (f64::from(m.position().x), f64::from(m.position().y));
        let (mw, mh) = (f64::from(m.size().width), f64::from(m.size().height));
        let margin = 8.0 * scale;

        let (x, y) = match self.anchor {
            Some(a) => {
                let x = a.x + a.w / 2.0 - w / 2.0;
                // Menu bar at the top (macOS, many Linux desktops) → open below the icon;
                // taskbar at the bottom (Windows) → open above it.
                let y = if a.y + a.h / 2.0 < my + mh / 2.0 {
                    a.y + a.h + gap
                } else {
                    a.y - h - gap
                };
                (x, y)
            }
            // No icon position (Linux AppIndicator): top-right corner, under the top bar.
            None => (mx + mw - w - margin, my + 40.0 * scale),
        };
        let x = x.clamp(mx + margin, (mx + mw - w - margin).max(mx + margin));
        let y = y.clamp(my, (my + mh - h).max(my));
        self.window
            .set_outer_position(PhysicalPosition::new(x.round(), y.round()));
    }

    /// Handles an event for the panel window. Returns a command for the display worker if
    /// the user changed a brightness.
    pub fn handle(&mut self, event: &WindowEvent) -> Option<PanelEvent> {
        let scale = self.window.scale_factor() as f32;
        let cmd = match event {
            WindowEvent::Focused(false) => {
                if !self.ui.is_dragging() {
                    self.hide();
                }
                None
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed && event.logical_key == Key::Escape =>
            {
                self.hide();
                None
            }
            WindowEvent::CursorMoved { position, .. } => self
                .ui
                .cursor_moved(position.x as f32 / scale, position.y as f32 / scale),
            WindowEvent::CursorLeft { .. } => {
                self.ui.cursor_left();
                None
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => match state {
                ElementState::Pressed if self.ui.over_keys_permission() => {
                    self.window.request_redraw();
                    return Some(PanelEvent::AllowKeys);
                }
                ElementState::Pressed => self.ui.press(),
                ElementState::Released => {
                    self.ui.release();
                    None
                }
                _ => None,
            },
            WindowEvent::MouseWheel { delta, .. } => {
                let steps = match delta {
                    MouseScrollDelta::LineDelta(_, y) => *y,
                    // Trackpads: ~25 logical px of scrolling per notch.
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / scale / 25.0,
                    _ => 0.0,
                };
                self.ui.wheel(steps)
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                self.place();
                None
            }
            _ => return None,
        };
        self.window.request_redraw();
        cmd.map(PanelEvent::Command)
    }

    pub fn redraw(&mut self) {
        if !self.visible {
            return;
        }
        let size = self.window.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return;
        };
        let Some(mut pm) = Pixmap::new(w.get(), h.get()) else {
            return;
        };
        self.ui.draw(&mut pm, self.window.scale_factor() as f32);

        if let Err(e) = self.surface.resize(w, h) {
            log::warn!("surface resize failed: {e}");
            return;
        }
        let Ok(mut buf) = self.surface.buffer_mut() else {
            return;
        };
        for (dst, px) in buf.iter_mut().zip(pm.pixels()) {
            *dst =
                (u32::from(px.red()) << 16) | (u32::from(px.green()) << 8) | u32::from(px.blue());
        }
        if let Err(e) = buf.present() {
            log::warn!("present failed: {e}");
        }
    }
}
