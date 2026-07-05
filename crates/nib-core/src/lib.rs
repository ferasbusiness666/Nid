//! nib-core — the document model and the hub of the whole architecture.
//!
//! Everything routes through this crate (PROJECT_SPEC §2): the UI edits the
//! document model, the renderer paints from it, and every file format
//! reads/writes it. Format code never touches the UI or renderer directly.
//!
//! Phase 1 builds the real content here: the `Document → Section → Paragraph
//! → Run` tree, the `ropey`-backed text buffer, and the command-pattern undo
//! stack. Phase 0 only reserves the crate so the workspace shape is final.
