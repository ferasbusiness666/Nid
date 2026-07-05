//! nib-plugins — the host side of the plugin system: `wasmtime` component
//! sandbox, manifest + per-capability permission gate, and the host
//! implementation of the plugin API (WIT-defined).
//!
//! Built in Phase 5. The permission model in PROJECT_SPEC §7 is a hard
//! requirement — capabilities a plugin didn't request (and the user didn't
//! grant) are never linked into its instance at all.
