//! nib-render — the render pipeline: DirectWrite text layout feeding Direct2D
//! paint, driven by the document model (PROJECT_SPEC §2).
//!
//! Phase 0 scope: stand up the Direct2D/DirectWrite factories and an HWND
//! render target, and prove the text pipeline end to end by drawing one
//! hardcoded string with mixed styles (size, weight, italic, color — the
//! same per-range styling mechanism real `Run`s will use in Phase 1).
//!
//! From Phase 1 on, layout is produced from `nib-core` documents instead of
//! the demo scene; this crate never reads files and never handles input.

#[cfg(windows)]
mod backend;

#[cfg(windows)]
pub use backend::Renderer;

/// Locate `needle` in `haystack` as a UTF-16 code-unit range — the unit
/// DirectWrite text ranges (`DWRITE_TEXT_RANGE`) are expressed in.
///
/// Platform-neutral so the offset math stays unit-testable on any host.
pub fn utf16_range(haystack: &str, needle: &str) -> Option<(u32, u32)> {
    let byte_start = haystack.find(needle)?;
    let start = haystack[..byte_start].encode_utf16().count() as u32;
    let len = needle.encode_utf16().count() as u32;
    Some((start, len))
}

#[cfg(test)]
mod tests {
    use super::utf16_range;

    #[test]
    fn ascii_offsets() {
        assert_eq!(utf16_range("hello world", "world"), Some((6, 5)));
    }

    #[test]
    fn offsets_after_non_ascii_are_utf16_units() {
        // "—" is U+2014: 3 UTF-8 bytes but a single UTF-16 code unit,
        // and "𝄞" is U+1D11E: a surrogate pair (two UTF-16 code units).
        assert_eq!(utf16_range("a—b", "b"), Some((2, 1)));
        assert_eq!(utf16_range("𝄞x", "x"), Some((2, 1)));
        assert_eq!(utf16_range("a𝄞", "𝄞"), Some((1, 2)));
    }

    #[test]
    fn missing_needle() {
        assert_eq!(utf16_range("abc", "z"), None);
    }
}
