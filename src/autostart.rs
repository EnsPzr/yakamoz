//! "Start at login" using each OS's native mechanism:
//! a LaunchAgent on macOS, the `Run` registry key on Windows, an XDG autostart entry on Linux.

use auto_launch::{AutoLaunch, AutoLaunchBuilder};

fn handle() -> anyhow::Result<AutoLaunch> {
    let exe = std::env::current_exe()?;
    let path = exe
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("executable path is not UTF-8"))?;
    Ok(AutoLaunchBuilder::new()
        .set_app_name("Yakamoz")
        .set_app_path(path)
        .build()?)
}

pub fn is_enabled() -> bool {
    handle().and_then(|h| Ok(h.is_enabled()?)).unwrap_or(false)
}

pub fn set(enabled: bool) -> anyhow::Result<()> {
    let h = handle()?;
    if enabled {
        h.enable()?
    } else {
        h.disable()?
    }
    Ok(())
}
