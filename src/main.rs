// Release builds on Windows are GUI apps: no console window behind the tray icon.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

//! Yakamoz — control the brightness of every monitor from the system tray.
//!
//! Privacy: Yakamoz has no network code and collects nothing. It only talks to your
//! displays (DDC/CI, the OS backlight API) and, if you enable it, writes a login item.

mod autostart;
mod backend;
mod i18n;
mod icon;
mod keys;
mod logo;
mod menu;
mod osd;
mod popup;
mod text;
mod ui;
mod worker;

use std::{
    sync::{Arc, Mutex, mpsc::Sender},
    time::{Duration, Instant},
};

use tao::{
    event::{Event, StartCause},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget},
    monitor::MonitorHandle,
};
use tray_icon::{
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent, menu::MenuEvent,
};

use crate::{
    keys::{KeyPress, Keys},
    menu::{Action, TrayMenu},
    osd::Osd,
    popup::{Anchor, PanelEvent, Popup},
    worker::{Command, Snapshot},
};

pub const REPO_URL: &str = "https://github.com/EnsPzr/yakamoz";

/// How often to ask the OS which monitors are connected. This is a cheap, local query that
/// never touches the monitors themselves.
const MONITOR_POLL: Duration = Duration::from_secs(2);
/// After a monitor is plugged in, it can take a moment before it answers DDC/CI, so the
/// displays are re-scanned twice.
const RESCAN_DELAYS: [Duration; 2] = [Duration::from_millis(1500), Duration::from_secs(5)];

/// What the OS reports about connected monitors; any change triggers a re-scan.
type MonitorSignature = Vec<(Option<String>, i32, i32, u32, u32)>;

fn monitor_signature<T>(target: &EventLoopWindowTarget<T>) -> MonitorSignature {
    let mut sig: MonitorSignature = target
        .available_monitors()
        .map(|m| {
            let (p, s) = (m.position(), m.size());
            (m.name(), p.x, p.y, s.width, s.height)
        })
        .collect();
    sig.sort();
    sig
}

enum UserEvent {
    Menu(MenuEvent),
    Tray(TrayIconEvent),
    Displays(Snapshot),
    Key(KeyPress),
}

/// Forwards brightness key presses into the event loop (the platform hooks need a
/// `Send + Sync` callback).
fn key_handler(proxy: EventLoopProxy<UserEvent>) -> impl Fn(KeyPress) + Send + Sync + 'static {
    let proxy = Mutex::new(proxy);
    move |press| {
        if let Ok(p) = proxy.lock() {
            let _ = p.send_event(UserEvent::Key(press));
        }
    }
}

/// How the keyboard row / menu item should look for a key-handling status.
fn keys_row(status: keys::Status) -> Option<keys::Status> {
    (status != keys::Status::Unavailable).then_some(status)
}

/// The display a brightness key should act on, and the monitor to show the indicator on.
fn key_target<T>(
    target: &EventLoopWindowTarget<T>,
    press: &KeyPress,
    displays: &[(String, String, bool)],
) -> Option<(String, Option<MonitorHandle>)> {
    let monitors: Vec<MonitorHandle> = target.available_monitors().collect();

    // macOS resolves the display from the event itself.
    #[cfg(target_os = "macos")]
    if let Some(id) = &press.display {
        use tao::platform::macos::MonitorHandleExtMacOS;
        let monitor = monitors
            .iter()
            .find(|m| format!("cg:{}", m.native_id()) == *id)
            .cloned();
        return Some((id.clone(), monitor));
    }
    #[cfg(not(target_os = "macos"))]
    let _ = press;

    // Otherwise: the monitor under the mouse pointer.
    let pos = target.cursor_position().ok();
    let monitor = pos.and_then(|p| {
        monitors
            .iter()
            .find(|m| {
                let (o, s) = (m.position(), m.size());
                p.x >= f64::from(o.x)
                    && p.x < f64::from(o.x) + f64::from(s.width)
                    && p.y >= f64::from(o.y)
                    && p.y < f64::from(o.y) + f64::from(s.height)
            })
            .cloned()
    });

    let id = monitor.as_ref().and_then(|m| match_display(m, displays));
    let id = id.or_else(|| (displays.len() == 1).then(|| displays[0].0.clone()))?;
    Some((id, monitor))
}

/// Maps an OS monitor to one of our displays (Windows: by device name).
#[cfg(target_os = "windows")]
fn match_display(m: &MonitorHandle, displays: &[(String, String, bool)]) -> Option<String> {
    // Ours: `win:\\.\DISPLAY1\Monitor0`; the OS monitor: `\\.\DISPLAY1`.
    use tao::platform::windows::MonitorHandleExtWindows;
    let name = m.native_id();
    let exact = format!("win:{name}");
    let prefix = format!("win:{name}\\");
    displays
        .iter()
        .find(|(id, ..)| *id == exact || id.starts_with(&prefix))
        .map(|(id, ..)| id.clone())
}

/// Maps an OS monitor to one of our displays (Linux: by model name). GDK monitors and
/// backlight / i2c devices share no id, so match the model name and treat laptop
/// connectors (eDP, LVDS, DSI) as the built-in panel.
#[cfg(target_os = "linux")]
fn match_display(m: &MonitorHandle, displays: &[(String, String, bool)]) -> Option<String> {
    let name = m.name().unwrap_or_default().to_lowercase();
    let by_model = displays.iter().find(|(_, n, builtin)| {
        let n = n.to_lowercase();
        !builtin && !n.is_empty() && !name.is_empty() && (name.contains(&n) || n.contains(&name))
    });
    if let Some((id, ..)) = by_model {
        return Some(id.clone());
    }
    let internal = ["edp", "lvds", "dsi"].iter().any(|c| name.contains(c));
    let externals = displays.iter().filter(|d| !d.2).count();
    displays
        .iter()
        .find(|d| d.2 && (internal || externals == 0))
        .map(|(id, ..)| id.clone())
}

/// macOS resolves the display from the key event itself (see `key_target`).
#[cfg(target_os = "macos")]
fn match_display(_m: &MonitorHandle, _displays: &[(String, String, bool)]) -> Option<String> {
    None
}

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();

    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--list" | "-l") => return cli_list(),
        Some("--languages") => {
            for l in i18n::LANGUAGES {
                println!("{:<8} {}", l.code, l.name);
            }
            return;
        }
        Some("--version" | "-V") => return println!("yakamoz {}", env!("CARGO_PKG_VERSION")),
        Some("--help" | "-h") => return print_help(),
        #[cfg(feature = "preview")]
        Some("--preview") => return preview(&args[1..]),
        #[cfg(feature = "preview")]
        Some("--preview-osd") => {
            let out = args.get(1).map_or("yakamoz-osd.png", String::as_str);
            let t = i18n::find(args.get(2).map_or("tr", String::as_str));
            let value = args.get(3).and_then(|v| v.parse().ok()).unwrap_or(65);
            let mut pm = tiny_skia::Pixmap::new(400, 400).expect("pixmap");
            osd::draw(&mut pm, &text::Fonts::load(), t, value, 2.0);
            pm.save_png(out).expect("write png");
            return println!("wrote {out}");
        }
        #[cfg(feature = "preview")]
        Some("--preview-tray") => {
            let out = args.get(1).map_or("yakamoz-tray.png", String::as_str);
            preview_tray(out);
            return println!("wrote {out}");
        }
        #[cfg(feature = "preview")]
        Some("--export-icons") => {
            let dir = args.get(1).map_or("assets/icons", String::as_str);
            if let Err(e) = logo::export_icons(std::path::Path::new(dir)) {
                eprintln!("export failed: {e:#}");
                std::process::exit(1);
            }
            return println!("icons written to {dir}");
        }
        Some(other) => {
            eprintln!("unknown argument: {other}\n");
            print_help();
            std::process::exit(2);
        }
        None => {}
    }

    run_tray();
}

fn run_tray() {
    let t = i18n::strings();

    #[allow(unused_mut)]
    let mut event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();

    // Menu-bar only: no Dock icon, no app switcher entry.
    #[cfg(target_os = "macos")]
    {
        use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
        event_loop.set_activation_policy(ActivationPolicy::Accessory);
    }

    let proxy = event_loop.create_proxy();
    MenuEvent::set_event_handler(Some(Arc::new(move |e| {
        let _ = proxy.send_event(UserEvent::Menu(e));
    })));
    let proxy = event_loop.create_proxy();
    TrayIconEvent::set_event_handler(Some(move |e| {
        let _ = proxy.send_event(UserEvent::Tray(e));
    }));
    let proxy = event_loop.create_proxy();
    let worker: Sender<Command> = worker::spawn(move |snap| {
        let _ = proxy.send_event(UserEvent::Displays(snap));
    });

    let mut tray: Option<TrayIcon> = None;
    let mut menu: Option<TrayMenu> = None;
    let mut panel: Option<Popup> = None;
    let mut monitors: MonitorSignature = Vec::new();
    let mut tray_light = icon::light_taskbar();
    let mut next_poll = Instant::now() + MONITOR_POLL;
    let mut pending_rescans: Vec<Instant> = Vec::new();
    let mut osd: Option<Osd> = None;
    let mut keys: Option<Keys> = None;
    let key_proxy = event_loop.create_proxy();

    event_loop.run(move |event, target, control_flow| {
        if matches!(*control_flow, ControlFlow::ExitWithCode(_)) {
            return; // quitting: don't overwrite the exit request
        }

        // Watch for monitors being connected or disconnected.
        let now = Instant::now();
        if now >= next_poll {
            next_poll = now + MONITOR_POLL;
            // Windows: follow the taskbar switching between light and dark.
            let light = icon::light_taskbar();
            if light != tray_light {
                tray_light = light;
                if let Some(tray) = &tray {
                    let _ = tray.set_icon(Some(tray_image()));
                }
            }
            let sig = monitor_signature(target);
            if sig != monitors {
                log::info!("monitor configuration changed; re-scanning displays");
                monitors = sig;
                pending_rescans = RESCAN_DELAYS.iter().map(|d| now + *d).collect();
            }
        }
        if pending_rescans.iter().any(|t| *t <= now) {
            pending_rescans.retain(|t| *t > now);
            let _ = worker.send(Command::Rescan);
        }
        // macOS: start handling the brightness keys as soon as the permission is granted.
        #[cfg(target_os = "macos")]
        if keys
            .as_ref()
            .is_some_and(|k| k.status == keys::Status::NeedsPermission)
            && keys::is_trusted()
        {
            let k = Keys::start(key_handler(key_proxy.clone()));
            if let Some(p) = &mut panel {
                p.set_keys_status(keys_row(k.status));
            }
            if let Some(m) = &menu {
                m.set_keys_status(Some(k.status));
            }
            keys = Some(k);
        }
        if let Some(o) = &mut osd {
            o.tick(now);
        }
        let wake = pending_rescans
            .iter()
            .copied()
            .chain(osd.as_ref().and_then(Osd::deadline))
            .fold(next_poll, Instant::min);
        *control_flow = ControlFlow::WaitUntil(wake);

        match event {
            // Tray icon and panel are created once the loop runs (macOS requirement).
            Event::NewEvents(StartCause::Init) => {
                monitors = monitor_signature(target);
                let m = TrayMenu::build(t, autostart::is_enabled());
                match build_tray(t, &m) {
                    Ok(icon) => tray = Some(icon),
                    Err(e) => {
                        log::error!("could not create the tray icon: {e}");
                        *control_flow = ControlFlow::Exit;
                        return;
                    }
                }
                menu = Some(m);
                match Popup::new(target, ui::Ui::new(t)) {
                    Ok(p) => panel = Some(p),
                    Err(e) => log::error!("could not create the brightness panel: {e:#}"),
                }
                match Osd::new(target, t) {
                    Ok(o) => osd = Some(o),
                    Err(e) => log::error!("could not create the brightness indicator: {e:#}"),
                }
                let k = Keys::start(key_handler(key_proxy.clone()));
                if let Some(p) = &mut panel {
                    p.set_keys_status(keys_row(k.status));
                }
                if let Some(m) = &menu {
                    m.set_keys_status(Some(k.status));
                }
                keys = Some(k);
            }

            // A brightness key (macOS) or shortcut (Windows, Linux): change the display under
            // the pointer and show the indicator near the bottom of it.
            Event::UserEvent(UserEvent::Key(press)) => {
                let active = keys
                    .as_ref()
                    .is_some_and(|k| k.status == keys::Status::Active);
                if let Some(p) = panel.as_mut().filter(|_| active) {
                    let displays = p.ui.displays();
                    match key_target(target, &press, &displays) {
                        Some((id, monitor)) => {
                            log::debug!(
                                "brightness key → {id} (indicator on {:?})",
                                monitor.as_ref().and_then(MonitorHandle::name)
                            );
                            if let Some((cmd, value)) = p.ui.step(&id, press.delta) {
                                if let Some(cmd) = cmd {
                                    let _ = worker.send(cmd);
                                }
                                if let Some(o) = &mut osd {
                                    o.show(monitor.as_ref(), value);
                                }
                                p.refresh();
                            }
                        }
                        None => {
                            log::info!("brightness key: no controllable display under the pointer")
                        }
                    }
                }
            }

            Event::UserEvent(UserEvent::Displays(snap)) => {
                if let Some(p) = &mut panel {
                    p.set_snapshot(&snap);
                }
            }

            // Left click: open / close the panel. Right click shows the menu (handled by
            // the OS). Opening also re-reads brightness, so changes made with a monitor's
            // own buttons show up; the worker rate-limits this.
            Event::UserEvent(UserEvent::Tray(TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                rect,
                ..
            })) => {
                if let Some(p) = &mut panel {
                    let anchor = Anchor {
                        x: rect.position.x,
                        y: rect.position.y,
                        w: f64::from(rect.size.width),
                        h: f64::from(rect.size.height),
                    };
                    if p.toggle(Some(anchor)) {
                        let _ = worker.send(Command::Refresh);
                    }
                }
            }

            Event::WindowEvent {
                window_id, event, ..
            } => {
                if let Some(p) = panel.as_mut().filter(|p| p.id() == window_id) {
                    match p.handle(&event) {
                        Some(PanelEvent::Command(cmd)) => {
                            let _ = worker.send(cmd);
                        }
                        Some(PanelEvent::AllowKeys) => request_keys_permission(),
                        None => {}
                    }
                }
            }

            Event::RedrawRequested(window_id) => {
                if let Some(p) = panel.as_mut().filter(|p| p.id() == window_id) {
                    p.redraw();
                }
                if let Some(o) = osd.as_mut().filter(|o| o.id() == window_id) {
                    o.redraw();
                }
            }

            Event::UserEvent(UserEvent::Menu(e)) => match Action::parse(&e.id) {
                Some(Action::OpenPanel) => {
                    if let Some(p) = &mut panel
                        && !p.is_visible()
                    {
                        p.show(None);
                        let _ = worker.send(Command::Refresh);
                    }
                }
                Some(Action::BrightnessKeys) => request_keys_permission(),
                Some(Action::Refresh) => {
                    let _ = worker.send(Command::Rescan);
                }
                Some(Action::ToggleAutostart) => {
                    let want = !autostart::is_enabled();
                    if let Err(e) = autostart::set(want) {
                        log::error!("could not change start-at-login: {e:#}");
                    }
                    if let Some(m) = &menu {
                        m.set_autostart_checked(autostart::is_enabled());
                    }
                }
                Some(Action::OpenSource) => open_url(REPO_URL),
                Some(Action::Quit) => {
                    panel.take();
                    tray.take();
                    *control_flow = ControlFlow::Exit;
                }
                None => {}
            },

            _ => {}
        }
    });
}

/// macOS: show the system prompt for the Accessibility permission the brightness keys need.
/// The event loop notices when it is granted and starts handling the keys.
fn request_keys_permission() {
    #[cfg(target_os = "macos")]
    keys::request_permission();
}

/// The tray icon image at the size and in the colours the current taskbar wants.
fn tray_image() -> Icon {
    // macOS menu bar icons are monochrome "template" images that adapt to light/dark mode.
    let template = cfg!(target_os = "macos");
    let size = icon::tray_size();
    Icon::from_rgba(icon::rgba(size, template), size, size).expect("valid icon")
}

fn build_tray(t: &i18n::Strings, menu: &TrayMenu) -> tray_icon::Result<TrayIcon> {
    let icon = tray_image();
    // `with_icon_templated` only exists on macOS.
    #[cfg(target_os = "macos")]
    let builder = TrayIconBuilder::new().with_icon_templated(icon);
    #[cfg(not(target_os = "macos"))]
    let builder = TrayIconBuilder::new().with_icon(icon);
    builder
        .with_tooltip(t.tooltip)
        .with_menu(Box::new(menu.menu.clone()))
        // Left click opens the panel; the menu is on right click.
        .with_menu_on_left_click(false)
        .build()
}

/// Opens a URL in the default browser. Only ever called from an explicit menu click.
fn open_url(url: &str) {
    #[cfg(target_os = "macos")]
    let result = std::process::Command::new("open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let result = std::process::Command::new("explorer").arg(url).spawn();
    #[cfg(target_os = "linux")]
    let result = std::process::Command::new("xdg-open").arg(url).spawn();

    if let Err(e) = result {
        log::warn!("could not open {url}: {e}");
    }
}

fn cli_list() {
    let displays = backend::enumerate();
    if displays.is_empty() {
        println!("No controllable displays found.");
        return;
    }
    for (i, mut d) in displays.into_iter().enumerate() {
        let name = match d.label() {
            backend::Label::BuiltIn => "Built-in display".to_owned(),
            backend::Label::Named(n) => n,
        };
        match d.get() {
            Ok(b) => println!("{i}: {name} — {b}%"),
            Err(e) => println!("{i}: {name} — unavailable ({e:#})"),
        }
    }
}

/// Developer aid (`--features preview`): render the panel with sample data to a PNG.
/// Usage: `yakamoz --preview out.png [tr|en] [scale] [displays]`
#[cfg(feature = "preview")]
fn preview(args: &[String]) {
    use backend::Label;
    use worker::DisplayState;

    let out = args.first().map_or("yakamoz-preview.png", String::as_str);
    let t = i18n::find(args.get(1).map_or("tr", String::as_str));
    let scale: f32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(2.0);
    let n: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(2);

    let samples = [
        (Label::BuiltIn, Some(62)),
        (Label::Named("DELL U2720Q".into()), Some(45)),
        (
            Label::Named("LG UltraFine 5K Super Long Model Name".into()),
            None,
        ),
    ];
    let snap: Snapshot = samples
        .into_iter()
        .cycle()
        .take(n)
        .enumerate()
        .map(|(i, (label, brightness))| DisplayState {
            id: format!("preview-{i}"),
            label,
            brightness,
        })
        .collect();
    let mut ui = ui::Ui::new(t);
    if n > 0 {
        ui.set_snapshot(&snap);
    }
    // 5th argument: keyboard row state — "on" (default), "permission" or "off".
    ui.set_keys_status(match args.get(4).map(String::as_str) {
        Some("off") => None,
        Some("permission") => Some(keys::Status::NeedsPermission),
        _ => Some(keys::Status::Active),
    });
    ui.preview_hover();
    let (w, h) = (
        (ui::WIDTH * scale).round() as u32,
        (ui.height() * scale).round() as u32,
    );
    let mut pm = tiny_skia::Pixmap::new(w, h).expect("pixmap");
    ui.draw(&mut pm, scale);
    pm.save_png(out).expect("write png");
    println!("wrote {out} ({w}×{h})");
}

fn print_help() {
    println!(
        "yakamoz {} — control the brightness of every monitor from the system tray\n\n\
         USAGE:\n    yakamoz            start the tray app\n    \
         yakamoz --list     print detected displays and their brightness\n    \
         yakamoz --languages  list the UI languages (pick one with YAKAMOZ_LANG=<code>)\n    \
         yakamoz --version  print the version\n\n\
         Left-click the tray icon for the brightness panel (drag or scroll the sliders),\n\
         right-click it for settings. Set RUST_LOG=info for diagnostic output.",
        env!("CARGO_PKG_VERSION")
    );
}

/// Developer aid: the tray icon at 16/20/24/32 px on a dark and a light taskbar, magnified
/// 6× without smoothing so every pixel shows.
#[cfg(feature = "preview")]
fn preview_tray(out: &str) {
    use tiny_skia::{Color, FilterQuality, Pixmap, PixmapPaint, Transform};
    const ZOOM: f32 = 6.0;
    let sizes = [16u32, 20, 24, 32];
    let cell = 40.0 * ZOOM;
    let mut pm =
        Pixmap::new((cell * sizes.len() as f32) as u32, (cell * 2.0) as u32).expect("pixmap");
    for (row, light) in [false, true].into_iter().enumerate() {
        let bg = if light {
            Color::from_rgba8(0xF3, 0xF3, 0xF3, 255)
        } else {
            Color::from_rgba8(0x1C, 0x1C, 0x1C, 255)
        };
        let band = tiny_skia::Rect::from_xywh(0.0, row as f32 * cell, pm.width() as f32, cell)
            .expect("rect");
        let mut paint = tiny_skia::Paint::default();
        paint.set_color(bg);
        pm.fill_rect(band, &paint, Transform::identity(), None);
        for (col, &size) in sizes.iter().enumerate() {
            let mut icon = Pixmap::new(size, size).expect("pixmap");
            logo::draw_tray(&mut icon, 0.0, 0.0, size as f32, light);
            let x = col as f32 * cell + (cell - size as f32 * ZOOM) / 2.0;
            let y = row as f32 * cell + (cell - size as f32 * ZOOM) / 2.0;
            let p = PixmapPaint {
                quality: FilterQuality::Nearest,
                ..PixmapPaint::default()
            };
            pm.draw_pixmap(
                0,
                0,
                icon.as_ref(),
                &p,
                Transform::from_row(ZOOM, 0.0, 0.0, ZOOM, x, y),
                None,
            );
        }
    }
    pm.save_png(out).expect("write png");
}
