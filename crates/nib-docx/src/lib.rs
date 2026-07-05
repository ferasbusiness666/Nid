//! nib-docx — OOXML (`.docx`) reader/writer (ECMA-376 / ISO-IEC 29500).
//!
//! Maps `.docx` packages to and from the `nib-core` document model, and only
//! that — no UI or rendering dependencies, per PROJECT_SPEC §2.
//!
//! Lands in Phase 1 (minimal lossless subset: single section, paragraphs +
//! runs + inline formatting), grows to full fidelity in Phase 2. Planned
//! internals per spec §6: `zip` for the container, `quick-xml` for the parts,
//! `docx-rs` as a reference implementation. Crate versions get re-verified on
//! crates.io when Phase 1 starts.
