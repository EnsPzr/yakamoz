//! The right-click tray menu. Brightness itself lives in the panel (see `ui.rs`);
//! this menu only holds app-level actions.

use tray_icon::menu::{CheckMenuItem, Menu, MenuId, MenuItem, PredefinedMenuItem};

use crate::i18n::Strings;

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    OpenPanel,
    Refresh,
    ToggleAutostart,
    OpenSource,
    Quit,
}

impl Action {
    pub fn parse(id: &MenuId) -> Option<Self> {
        Some(match id.as_ref() {
            "panel" => Action::OpenPanel,
            "refresh" => Action::Refresh,
            "autostart" => Action::ToggleAutostart,
            "source" => Action::OpenSource,
            "quit" => Action::Quit,
            _ => return None,
        })
    }
}

pub struct TrayMenu {
    pub menu: Menu,
    autostart: CheckMenuItem,
}

impl TrayMenu {
    pub fn build(t: &Strings, autostart_on: bool) -> Self {
        let menu = Menu::new();
        let autostart =
            CheckMenuItem::with_id("autostart", t.start_at_login, true, autostart_on, None);
        let _ = menu.append_items(&[
            &MenuItem::with_id("panel", t.open_panel, true, None),
            &PredefinedMenuItem::separator(),
            &MenuItem::with_id("refresh", t.refresh, true, None),
            &autostart,
            &PredefinedMenuItem::separator(),
            &MenuItem::with_id("source", t.source_code, true, None),
            &MenuItem::with_id("quit", t.quit, true, None),
        ]);
        Self { menu, autostart }
    }

    pub fn set_autostart_checked(&self, on: bool) {
        self.autostart.set_checked(on);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ids() {
        assert_eq!(
            Action::parse(&MenuId::new("panel")),
            Some(Action::OpenPanel)
        );
        assert_eq!(Action::parse(&MenuId::new("quit")), Some(Action::Quit));
        assert_eq!(Action::parse(&MenuId::new("nope")), None);
    }
}
