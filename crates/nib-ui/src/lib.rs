//! nib-ui — the UI shell: main window, message loop, and (in later phases)
//! toolbar, panels, dialogs, and the command palette.
//!
//! This crate owns Win32 windowing and input. It talks to `nib-render` for
//! painting and — from Phase 1 on — to `nib-core` for every document edit.
//! It never touches file formats directly (PROJECT_SPEC §2).

#[cfg(windows)]
mod window;

#[cfg(windows)]
pub use window::run;
