//! Embeds the app icon and version info into the Windows executable.
//! On every other platform this does nothing.

fn main() {
    println!("cargo:rerun-if-changed=assets/icons/yakamoz.ico");
    println!("cargo:rerun-if-changed=build.rs");

    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
        let icon = std::path::Path::new(&dir)
            .join("assets")
            .join("icons")
            .join("yakamoz.ico");
        let mut res = winresource::WindowsResource::new();
        // ASCII only: the resource compiler is picky about code pages.
        res.set_icon(&icon.to_string_lossy())
            // Windows shows FileDescription as the app's name (Task Manager, the
            // notification area settings, Startup apps), so it is just the name.
            .set("ProductName", "Yakamoz")
            .set("FileDescription", "Yakamoz")
            .set("InternalName", "Yakamoz")
            .set("OriginalFilename", "Yakamoz.exe")
            .set("LegalCopyright", "MIT License, the Yakamoz contributors");
        // Locally a missing resource compiler only warns; release builds (CI) must not
        // ship an exe without its icon and name.
        if let Err(e) = res.compile() {
            if std::env::var_os("CI").is_some() {
                panic!("could not embed the Windows icon and version info: {e}");
            }
            println!("cargo:warning=could not embed the Windows icon: {e}");
        }
    }
}
