//! Windows / Linux (X11): a global shortcut, Ctrl+Alt+PageUp / PageDown.

use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
    hotkey::{Code, HotKey, Modifiers},
};

use super::{KeyPress, STEP};

pub struct Shortcuts {
    _manager: GlobalHotKeyManager,
}

impl Shortcuts {
    pub fn register(on_key: impl Fn(KeyPress) + Send + Sync + 'static) -> anyhow::Result<Self> {
        let manager = GlobalHotKeyManager::new()?;
        let mods = Some(Modifiers::CONTROL | Modifiers::ALT);
        let up = HotKey::new(mods, Code::PageUp);
        let down = HotKey::new(mods, Code::PageDown);
        manager.register(up)?;
        manager.register(down)?;
        let (up_id, down_id) = (up.id(), down.id());
        GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
            if e.state != HotKeyState::Pressed {
                return;
            }
            let delta = if e.id == up_id {
                STEP
            } else if e.id == down_id {
                -STEP
            } else {
                return;
            };
            on_key(KeyPress {
                delta,
                display: None,
            });
        }));
        Ok(Self { _manager: manager })
    }
}
