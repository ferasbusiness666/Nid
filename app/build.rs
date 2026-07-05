//! Embeds the app icon and version info as Windows resources (spec §8).
//!
//! Only runs for Windows targets. If no resource compiler is available
//! (cross-compiling without `rc.exe` / `llvm-rc` / `windres`), the build
//! still succeeds — the exe just lacks its icon and version block — so
//! `cargo check --target x86_64-pc-windows-msvc` works from any host.

fn main() {
    println!("cargo:rerun-if-changed=resources/app.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut res = winresource::WindowsResource::new();
    // Id must match `load_app_icon` in nib-ui (LoadImageW by resource name).
    res.set_icon_with_id("resources/app.ico", "nib_app_icon");
    res.set("ProductName", "Nib");
    res.set("FileDescription", "Nib — native word processor");
    res.set("OriginalFilename", "nib.exe");
    res.set("LegalCopyright", "Copyright (c) 2026 Nib contributors, MIT License");

    if let Err(e) = res.compile() {
        println!("cargo:warning=icon/version resources not embedded (no resource compiler?): {e}");
    }
}
