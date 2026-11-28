//! macOS: Apple panels (built-in, Studio Display, Pro Display XDR) through the system's
//! DisplayServices framework, every other monitor through DDC/CI (Intel and Apple Silicon).

use std::rc::Rc;

use anyhow::{Context, bail};
use core_graphics::display::CGDisplay;
use libloading::Library;

use super::{Display, Label, ddc_common};

const DISPLAY_SERVICES: &str =
    "/System/Library/PrivateFrameworks/DisplayServices.framework/DisplayServices";

type GetFn = unsafe extern "C" fn(u32, *mut f32) -> i32;
type SetFn = unsafe extern "C" fn(u32, f32) -> i32;
type CanFn = unsafe extern "C" fn(u32) -> bool;

/// Thin wrapper around the private DisplayServices framework, loaded at runtime so the
/// binary still starts if Apple ever moves it.
struct DisplayServices {
    get: GetFn,
    set: SetFn,
    can: Option<CanFn>,
    _lib: Library,
}

impl DisplayServices {
    fn load() -> anyhow::Result<Self> {
        // SAFETY: loading a system framework; symbol signatures match the ones used by
        // the macOS brightness keys (and by MonitorControl / Lunar).
        unsafe {
            let lib = Library::new(DISPLAY_SERVICES)?;
            let get = *lib.get::<GetFn>(b"DisplayServicesGetBrightness\0")?;
            let set = *lib.get::<SetFn>(b"DisplayServicesSetBrightness\0")?;
            let can = lib
                .get::<CanFn>(b"DisplayServicesCanChangeBrightness\0")
                .ok()
                .map(|s| *s);
            Ok(Self {
                get,
                set,
                can,
                _lib: lib,
            })
        }
    }

    fn can_change(&self, id: u32) -> bool {
        match self.can {
            // SAFETY: plain C call with a display id.
            Some(can) => unsafe { can(id) },
            None => CGDisplay::new(id).is_builtin(),
        }
    }
}

pub fn enumerate() -> Vec<Box<dyn Display>> {
    let mut out: Vec<Box<dyn Display>> = Vec::new();

    let services = match DisplayServices::load() {
        Ok(s) => Some(Rc::new(s)),
        Err(e) => {
            log::warn!("DisplayServices unavailable: {e}");
            None
        }
    };

    let mut ddc_monitors = ddc_macos::Monitor::enumerate().unwrap_or_else(|e| {
        log::warn!("DDC enumeration failed: {e}");
        Vec::new()
    });

    let ids = CGDisplay::active_displays().unwrap_or_default();
    for id in ids {
        let cg = CGDisplay::new(id);
        // Mirrored displays share one picture; only control the primary of each set.
        if cg.is_in_mirror_set() && cg.mirrors_display() != 0 {
            continue;
        }
        let ddc_pos = ddc_monitors.iter().position(|m| m.handle().id == id);

        if let Some(svc) = services.as_ref().filter(|s| s.can_change(id)) {
            let label = if cg.is_builtin() {
                Label::BuiltIn
            } else {
                let name = ddc_pos
                    .and_then(|i| ddc_monitors[i].product_name())
                    .unwrap_or_else(|| "Apple Display".to_owned());
                Label::Named(name)
            };
            if let Some(i) = ddc_pos {
                ddc_monitors.remove(i);
            }
            out.push(Box::new(Apple {
                id,
                label,
                svc: Rc::clone(svc),
            }));
            continue;
        }

        if let Some(i) = ddc_pos {
            let mut mon = ddc_monitors.remove(i);
            match ddc_common::get(&mut mon) {
                Ok((_, max)) => {
                    let name = mon.description();
                    out.push(Box::new(External { id, mon, name, max }));
                }
                Err(e) => log::info!("display {id} does not answer DDC/CI: {e:#}"),
            }
        }
    }

    out
}

struct Apple {
    id: u32,
    label: Label,
    svc: Rc<DisplayServices>,
}

impl Display for Apple {
    fn id(&self) -> String {
        format!("cg:{}", self.id)
    }
    fn label(&self) -> Label {
        self.label.clone()
    }
    fn get(&mut self) -> anyhow::Result<u8> {
        let mut v = 0.0f32;
        // SAFETY: `v` is a valid out-pointer for the duration of the call.
        let rc = unsafe { (self.svc.get)(self.id, &mut v) };
        if rc != 0 {
            bail!("DisplayServicesGetBrightness returned {rc}");
        }
        Ok((v.clamp(0.0, 1.0) * 100.0).round() as u8)
    }
    fn set(&mut self, percent: u8) -> anyhow::Result<()> {
        let v = f32::from(percent.min(100)) / 100.0;
        // SAFETY: plain C call.
        let rc = unsafe { (self.svc.set)(self.id, v) };
        if rc != 0 {
            bail!("DisplayServicesSetBrightness returned {rc}");
        }
        Ok(())
    }
}

struct External {
    id: u32,
    mon: ddc_macos::Monitor,
    name: String,
    max: u16,
}

impl Display for External {
    fn id(&self) -> String {
        format!("cg:{}", self.id)
    }
    fn label(&self) -> Label {
        Label::Named(self.name.clone())
    }
    fn get(&mut self) -> anyhow::Result<u8> {
        let (pct, max) = ddc_common::get(&mut self.mon).context(self.name.clone())?;
        self.max = max;
        Ok(pct)
    }
    fn set(&mut self, percent: u8) -> anyhow::Result<()> {
        ddc_common::set(&mut self.mon, percent, self.max)
    }
}
