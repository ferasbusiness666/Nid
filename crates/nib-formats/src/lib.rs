//! nib-formats — secondary format handlers: `.txt`, `.rtf`, PDF export,
//! `.odt` as a later stretch.
//!
//! Like `nib-docx`, this crate converts between files and the `nib-core`
//! document model only. `.txt` lands in Phase 1; PDF export in Phase 2 (the
//! spec flags `rdocx` as the crate to evaluate first — do that evaluation
//! against crates.io/its repo at Phase 2 time, not from the spec's snapshot).
