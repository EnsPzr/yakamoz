//! Embeds the app icon and version info into the Windows executable.
//! On every other platform this does nothing.

fn main() {
    println!("cargo:rerun-if-changed=assets/icons/yakamoz.ico");

    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icons/yakamoz.ico")
            .set("ProductName", "Yakamoz")
            .set("FileDescription", "Yakamoz — display brightness")
            .set("LegalCopyright", "MIT License, the Yakamoz contributors");
        if let Err(e) = res.compile() {
            panic!("failed to embed the Windows icon: {e}");
        }
    }
}
