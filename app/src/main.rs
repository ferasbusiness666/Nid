//! Nib — entry point.
//!
//! Everything lives in the workspace crates (PROJECT_SPEC §2/§3); this binary
//! just starts the UI shell. Debug builds keep the console subsystem so
//! `eprintln!` diagnostics are visible; release builds are pure GUI apps.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    match nib_ui::run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            // nib_ui::run already surfaced this in a message box.
            eprintln!("nib: fatal: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
    eprintln!(
        "Nib is a native Windows application (Win32 + Direct2D + DirectWrite).\n\
         Build it for Windows, e.g.:\n\
         \n\
             cargo build --target x86_64-pc-windows-gnu --release\n\
         \n\
         The platform-neutral crates (nib-core, nib-docx, nib-formats, plugins-sdk)\n\
         build and test natively on this host."
    );
    std::process::ExitCode::FAILURE
}
