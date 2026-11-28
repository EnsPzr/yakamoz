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
            .set("ProductName", "Yakamoz")
            .set("FileDescription", "Yakamoz - display brightness")
            .set("LegalCopyright", "MIT License, the Yakamoz contributors");
        // A missing icon must not block the build: warn and ship the exe without it.
        if let Err(e) = res.compile() {
            println!("cargo:warning=could not embed the Windows icon: {e}");
        }
    }
}
