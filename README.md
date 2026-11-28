<p align="center">
  <img src="assets/logo.svg" width="120" alt="Yakamoz logo">
</p>

<h1 align="center">Yakamoz</h1>

<p align="center">
  <b>Control the brightness of every monitor from your system tray.</b><br>
  macOS · Windows · Linux — written in Rust — collects nothing.
</p>

<p align="center">
  <a href="README.tr.md">Türkçe</a>
</p>

---

> **yakamoz** */ja.ka.moz/* — Turkish for the shimmer of moonlight on the sea at night.
> Often called one of the most beautiful untranslatable words.

Yakamoz lives in your menu bar / system tray. Click it and a small panel opens with a
slider for every connected display — the laptop panel and every external monitor. Drag a
slider or just scroll over it; one more slider sets all of them at once.

<p align="center">
  <img src="assets/screenshot.png" width="320" alt="The Yakamoz brightness panel">
</p>

## Features

- **A slider per display** — drag it, click anywhere on it, or scroll the mouse wheel /
  trackpad over it (2 % per notch).
- **See before you click** — hovering a slider shows the exact percentage under the
  pointer; while dragging, the bubble rides on the knob.
- **All at once** — the *All displays* slider sets every screen together.
- **Brightness keys follow your mouse** — press the keyboard brightness keys and the
  display under the pointer changes, with an indicator (icon + percentage) near its bottom.
  See [Keyboard](#keyboard).
- **Right-click for settings** — start at login, refresh, quit.
- **Native on each OS** — no Electron, no web view; a small single binary.
- **Hot-plug aware** — plug in or remove a monitor and its slider appears or disappears
  within a few seconds, even while the panel is open. No restart needed.
- **Reads real values** — values are re-read every time you open the panel, so
  changes made with the monitor's own buttons show up.
- **Start at login** — optional, using each OS's own mechanism.
- **35 languages** — follows your OS language, see [Languages](#languages).
- **Made in Türkiye** 🇹🇷 — the panel's footer carries the Turkish flag, in every language.
- **Private by design** — see below.

## Keyboard

| Platform | Keys | Notes |
|---|---|---|
| **macOS** | the brightness keys (☼ / ☼) · Shift+Option for 1 % steps | Yakamoz takes over the keys from macOS. Needs the **Accessibility** permission once: the panel and the menu offer *Click to allow*. |
| **Windows** | **Ctrl+Alt+PageUp / PageDown** | Laptop brightness keys are handled by firmware and never reach apps, so a shortcut is used. |
| **Linux** | **Ctrl+Alt+PageUp / PageDown** | Works on X11 sessions. Wayland doesn't let apps register global shortcuts. |

The display under the mouse pointer changes by 5 % per press, and a slightly translucent
indicator with the Yakamoz icon and the new percentage appears near the bottom of that display. The panel
shows the keys too (*Brightness keys* row).

## Privacy

Yakamoz **never collects data and has no network code at all**: no telemetry, no
analytics, no crash reporting, no update checks. It doesn't even link an HTTP library — a
[CI check](scripts/check-no-network.sh) fails the build if one ever enters the dependency
tree on any platform.

The only things Yakamoz touches on your machine:

| What | Why |
|---|---|
| Your displays (DDC/CI, OS backlight API) | to read and set brightness |
| A login item (LaunchAgent / `Run` registry key / XDG autostart file) | only if you enable *Start at login* |
| macOS Accessibility permission | only to catch the brightness keys; every other key and event passes through untouched and nothing is recorded |
| Your browser | only when you click *Source code* in the menu |

No config files, no logs written to disk.

## Languages

Yakamoz speaks **35 languages** and picks the one your operating system uses (anything
else falls back to English):

| | |
|---|---|
| **Latin script** | English · Türkçe · Azərbaycan dili · Deutsch · Français · Español · Português · Italiano · Català · Română · Nederlands · Svenska · Dansk · Norsk bokmål · Suomi · Eesti · Latviešu · Lietuvių · Polski · Čeština · Slovenčina · Magyar · Slovenščina · Hrvatski · Srpski (latinica) · Oʻzbekcha · Bahasa Indonesia · Bahasa Melayu · Tiếng Việt |
| **Cyrillic** | Русский · Українська · Български · Српски · Қазақ тілі |
| **Greek** | Ελληνικά |

Try another language without changing your OS: `YAKAMOZ_LANG=de yakamoz`
(`yakamoz --languages` lists the codes). Translations live in [`src/i18n.rs`](src/i18n.rs);
corrections and new languages are very welcome. A test checks that every string can be
drawn with the bundled font. Chinese, Japanese, Korean and right-to-left scripts (Arabic,
Hebrew, Persian) need extra fonts and text shaping and are on the roadmap.

## How it works

| Platform | Built-in / Apple displays | External monitors |
|---|---|---|
| **macOS** | `DisplayServices` (built-in, Studio Display, Pro Display XDR) | DDC/CI over I²C — Apple Silicon and Intel |
| **Windows** | `IOCTL_VIDEO_*_DISPLAY_BRIGHTNESS` | DDC/CI via the Monitor Configuration API |
| **Linux** | `/sys/class/backlight` via systemd-logind (no root) | DDC/CI over `/dev/i2c-*` |

External monitors must support **DDC/CI** (almost all do; on some it must be enabled in
the monitor's on-screen menu). TVs and some docks/adapters don't pass DDC through.

## Install

Download the latest build from [Releases](https://github.com/EnsPzr/yakamoz/releases).

| Platform | File |
|---|---|
| macOS (Apple Silicon + Intel) | `yakamoz-<version>-macos-universal.dmg` |
| Windows 10/11 (x64) | `yakamoz-<version>-windows-x64.exe` |
| Linux (x64) | `yakamoz-<version>-linux-x64` (executable) or `…-linux-x64.tar.gz` (with desktop entry and icon) |

### macOS

Open the `.dmg` and drag **Yakamoz** onto **Applications**. The build is not notarized
yet, so the first time right-click the app → **Open**, or run:

```sh
xattr -dr com.apple.quarantine /Applications/Yakamoz.app
```

### Windows

Run `yakamoz-<version>-windows-x64.exe`: it is a single portable file, nothing to install.
Windows SmartScreen may warn because the binary is not code-signed yet →
**More info → Run anyway**.

### Linux

Quickest: download the executable, then `chmod +x yakamoz-*-linux-x64 && ./yakamoz-*-linux-x64`.

To install it with a launcher entry and icon, use the `.tar.gz`:

```sh
tar xzf yakamoz-<version>-linux-x64.tar.gz && cd yakamoz-*-linux-x64
install -Dm755 yakamoz ~/.local/bin/yakamoz
install -Dm644 yakamoz.desktop ~/.local/share/applications/yakamoz.desktop
install -Dm644 yakamoz.svg ~/.local/share/icons/hicolor/scalable/apps/yakamoz.svg
```

Runtime needs GTK 3 and an AppIndicator library (`libayatana-appindicator3-1`).
On GNOME, enable the *AppIndicator and KStatusNotifierItem Support* extension to see tray icons.

**External monitors on Linux** need access to `/dev/i2c-*`:

```sh
sudo cp 60-yakamoz-i2c.rules /etc/udev/rules.d/
sudo groupadd --system i2c 2>/dev/null; sudo usermod -aG i2c "$USER"
echo i2c-dev | sudo tee /etc/modules-load.d/i2c-dev.conf
sudo modprobe i2c-dev && sudo udevadm trigger
# log out and back in
```

## Build from source

Requires Rust 1.92+.

```sh
git clone https://github.com/EnsPzr/yakamoz && cd yakamoz
cargo build --release
./target/release/yakamoz
```

Linux build dependencies (Debian/Ubuntu):

```sh
sudo apt install libgtk-3-dev libayatana-appindicator3-dev libxdo-dev libudev-dev
```

### Command line

```sh
yakamoz --list          # print detected displays and their brightness
yakamoz --languages     # list UI languages; pick one with YAKAMOZ_LANG=<code>
RUST_LOG=info yakamoz   # run with diagnostic output
```

### Packaging and icons

```sh
scripts/package-macos.sh   # dist/Yakamoz.app + dist/yakamoz-<version>-macos-<arch>.dmg
scripts/make-icons.sh      # regenerate assets/icons/* (.icns, .ico, PNGs) from src/logo.rs
```

## Releasing

Pushing to `main` runs nothing. Builds happen only for version tags:

```sh
# 1. bump `version` in Cargo.toml, commit
git tag v0.1.0
git push origin v0.1.0
```

The [Release workflow](.github/workflows/release.yml) then runs every check (format,
clippy, tests, the no-network guard on all platforms) and attaches the macOS `.dmg`, the
Windows `.exe` and the Linux executable to a GitHub release. The checks can also be started
by hand from the Actions tab (*CI → Run workflow*).

## Project layout

```
src/
  main.rs            event loop, tray icon, wiring
  popup.rs           borderless panel window (softbuffer, CPU-drawn)
  ui.rs              panel layout, drawing and slider input
  text.rs            text rendering with the bundled Inter font
  menu.rs            right-click menu
  worker.rs          background thread that owns all display handles
  backend/
    macos.rs         DisplayServices + DDC/CI
    windows.rs       Windows brightness APIs
    linux.rs         backlight (logind) + DDC/CI (i2c)
    ddc_common.rs    shared DDC/CI helpers
  logo.rs            the "Ay Kaydırıcı" mark (tray icon, panel, app icons)
  icon.rs            tray icon pixels
  i18n.rs            the 35 UI languages
  autostart.rs       start at login
build.rs             embeds the icon in the Windows .exe
assets/icons/        generated app icons (.icns, .ico, PNG)
scripts/             packaging, icon export, no-network guard
```

## Roadmap

- Global keyboard shortcuts
- Scroll on the tray icon itself to change brightness
- Light theme following the OS
- Chinese, Japanese, Korean and right-to-left languages
- Contrast and volume (DDC/CI) controls
- Signed / notarized builds, Homebrew, winget and Flathub packages

## Contributing

Issues and pull requests are welcome. Reports about specific monitors that don't work are
especially useful — please include the output of `RUST_LOG=info yakamoz --list`.

Any contribution must keep the privacy promise: **no network access, no data collection.**

## Disclaimer

Please read this before using Yakamoz.

- **No warranty.** Yakamoz is free software provided **"as is"**, without warranty of
  any kind, as stated in the [MIT License](LICENSE). You use it **at your own risk**.
- **It changes hardware settings.** Yakamoz sends DDC/CI commands to your monitors and
  calls your operating system's brightness APIs. The authors and contributors are **not
  liable** for any damage, malfunction, data loss or other harm, direct or indirect,
  arising from its use, including harm to monitors, laptops, graphics cards, docks or
  adapters.
- **Monitor memory wear.** Many monitors save the brightness to internal non-volatile
  memory with a limited number of write cycles. Yakamoz merges rapid slider movements
  into as few writes as possible, but very frequent changes may still add to that wear.
- **Very low brightness.** At or near 0 % some screens become almost black. You can
  always recover with the monitor's own buttons, the OS brightness keys, or by moving the
  slider back from another display.
- **Firmware quirks.** DDC/CI support differs between monitors. Some ignore it, some
  report wrong values, and a few have buggy firmware that misbehaves when they receive
  commands. Disable DDC/CI in the monitor's menu if you see problems.
- **Private and undocumented APIs.** On macOS, built-in and Apple displays are controlled
  through Apple's private `DisplayServices` framework. It may change or stop working
  after any macOS update.
- **No affiliation.** Yakamoz is an independent project. It is not affiliated with,
  endorsed by or sponsored by Apple, Microsoft, Dell, LG or any other manufacturer.
  All product names and trademarks belong to their owners and are used only to identify
  hardware.
- **Not a health product.** Yakamoz makes no medical or eye-health claims.
- **Unsigned builds.** Release binaries are not code-signed or notarized yet. Download
  them only from this repository's
  [Releases page](https://github.com/EnsPzr/yakamoz/releases), or build from source.

## License

[MIT](LICENSE). Bundled font: [Inter](https://github.com/rsms/inter), SIL Open Font License
([assets/fonts/OFL.txt](assets/fonts/OFL.txt)).
