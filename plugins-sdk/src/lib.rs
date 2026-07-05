//! nib-plugin-sdk — the PUBLIC crate plugin authors build against.
//!
//! Wraps the WIT-generated bindings in an ordinary, documented Rust API.
//! Plugins compile to WASM components (`cargo-component`) and run inside the
//! `nib-plugins` host sandbox.
//!
//! Built in Phase 5, together with the two reference plugins in `examples/`
//! (word-count-status, markdown-import) that prove the API end to end.
