# Nib — Native Word Processor for Windows
### Full Project Specification — v1.0

*"Nib" is a placeholder name — it only appears in a handful of config/branding spots below, all trivial to rename.*

---

## 0. What This Is

A ground-up, native Windows word processor written in Rust: real `.docx` compatibility, a modern minimal UI, a sandboxed plugin SDK, and genuine speed as a first-class feature rather than an afterthought.

**Honest framing, up front:** matching every one of Microsoft Word's thousands of features is a multi-hundred-person-year undertaking. Nobody solo-builds that, and promising it would set this project up to fail before it starts. What *is* realistic: an excellent, fast, modern editor that opens and saves real Word documents correctly, covers the formatting and tools people actually use day to day, and is architected so more advanced features — and third-party plugins — can be added indefinitely without a rewrite. This spec is phased so that Phase 1 alone is already a genuinely useful, shippable app. Everything after that is additive, not required.

**Non-negotiable pillars:**
1. **Speed** — native code, no interpreted UI layer, virtualized rendering, async I/O
2. **Correct file compatibility** — `.docx` in and out, solid enough that nothing breaks when a real Word user opens what Nib saved
3. **Modern, minimal UI** — not a 2003-era ribbon clone
4. **Excellent, provably-correct mouse and keyboard UX** — see Section 4.1; this is a hard requirement, not polish
5. **Real extensibility** — a sandboxed plugin SDK, live from Phase 5 onward

---

## 1. Technology Stack & Key Decisions

| Concern | Choice | Why |
|---|---|---|
| Language | Rust, latest stable (2024 edition or newer — confirm with `rustc --version`) | Speed, safety, what you already have installed |
| Windowing & input | Win32 via [`windows-rs`](https://github.com/microsoft/windows-rs) (Microsoft's own crate) | Official, actively maintained, zero-cost bindings to the real OS APIs |
| 2D rendering | Direct2D | GPU-accelerated, built to pair with DirectWrite, native to Windows |
| Text layout & shaping | DirectWrite | The single biggest reason to go native — see below |
| Text buffer | [`ropey`](https://github.com/cessen/ropey) | Rope data structure, fast edits on huge documents, battle-tested (used by the Helix editor) |
| Document model | Custom tree: `Document → Section → Paragraph → Run` (+ `Table`, `Image`, `Field`) | Mirrors OOXML's own shape, which massively simplifies `.docx` import/export |
| Primary & native file format | `.docx` (OOXML) — no separate proprietary format | Every file you create is already a real Word file. No format lock-in |
| Secondary formats | `.txt`, `.rtf` at launch; `.pdf` export in Phase 2; `.odt` as a later stretch | |
| `.docx` container/XML | [`zip`](https://crates.io/crates/zip) crate for the container, [`quick-xml`](https://crates.io/crates/quick-xml) for the XML parts; [`docx-rs`](https://crates.io/crates/docx-rs) as the reference/starting implementation | Established, actively used crate with existing coverage of tables, images, headers/footers, footnotes, bookmarks, TOC |
| PDF / HTML / Markdown export | Evaluate [`rdocx`](https://crates.io/crates/rdocx) | Newer pure-Rust crate — reads/writes `.docx` *and* renders PDF, HTML, and Markdown from the same document object, no LibreOffice dependency. Worth prototyping against for Phase 2 |
| Fonts | DirectWrite font APIs (`IDWriteFontCollection`, custom collection loaders) | Native system font enumeration, embedding, and fallback |
| Spell check | [`spellbound`](https://docs.rs/spellbound) (binds to Windows' native spell-check API) as primary; [`zspell`](https://crates.io/crates/zspell) as a pure-Rust fallback | Windows-only means you can use the OS's own dictionaries/language packs for free instead of bundling your own |
| Plugin sandboxing | WebAssembly via [`wasmtime`](https://wasmtime.dev/), using its Component Model + WIT interfaces | Mature, production-grade, capability-based security by default — a WASM module has *zero* host access unless explicitly wired up. WIT gives the plugin API real type safety at the host/guest boundary |
| Undo/redo | Command pattern over the document tree | Every edit is a reversible operation object; groups of operations batch into one undo step |
| Installer | `cargo-wix` (WiX-based MSI) | Standard, scriptable, works well with Cargo |
| Icon embedding | `winres` (or current equivalent) via `build.rs` | Embeds the `.ico` as a proper Windows resource |

### Why native over a Rust GUI framework (the decision you left to me)

**Win32 + Direct2D + DirectWrite**, not a Rust GUI framework (egui, Slint, GPUI, Xilem…). The reasoning: DirectWrite already *is* a professional rich-text layout engine — mixed fonts/sizes/colors within a paragraph, complex script shaping, justification, cursor hit-testing. That's the single hardest subsystem in a word processor, and on Windows it's solved for you. Most Rust GUI frameworks are optimized for app chrome (buttons, forms, lists); using one here would mean either fighting its text widget into doing rich-text word processing, or building a text layout engine on top of it anyway — paying the framework's overhead without saving the hard work.

Since this is Windows-only, there's also no cross-platform tax to justify a framework — and native gives the fastest possible cold start and typing latency, which is what you asked for directly. The real trade-off: you hand-build UI chrome (toolbar, panels, dialogs) instead of getting it free. Phase 0 includes a small internal Direct2D-based widget helper layer specifically so that chrome doesn't get hand-rolled a dozen separate times.

*(Linebender's `parley`/`vello`/`xilem` stack is a genuinely interesting pure-Rust alternative purpose-built for rich text — worth revisiting in a year, not worth betting the whole project on today given how fast it's still evolving.)*

---

## 2. Architecture Overview

Four layers, all routing through one hub:

- **UI shell** — window, toolbar, command palette, panels, dialogs, status bar
- **Document model** (the hub) — the `Document`/`Paragraph`/`Run` tree, the `ropey` buffer, and the undo stack
- **Render pipeline** — DirectWrite text layout feeding Direct2D paint, driven entirely by the Document model
- **Plugin host** — a WASM sandbox that talks to the Document model only through an explicit, permissioned API
- **File I/O** — the `.docx`/OOXML reader-writer and other format handlers, which only ever touch the Document model, never the UI or the renderer directly

The UI never touches a file format directly, and file-format code never touches rendering directly — everything routes through the Document model. That separation is what makes "open any Word file" and "sandboxed plugins" both tractable at the same time, instead of turning into a tangle.

---

## 3. Project Structure

```
nib/
├── Cargo.toml                   # workspace root
├── app/                         # main binary
│   ├── src/main.rs
│   ├── build.rs                 # embeds icon + version info
│   └── resources/
│       └── app.ico
├── crates/
│   ├── nib-core/                # Document model, ropey buffer, undo/redo
│   ├── nib-docx/                # OOXML (.docx) reader/writer
│   ├── nib-formats/             # .txt, .rtf, .pdf export, (.odt later)
│   ├── nib-render/              # Direct2D + DirectWrite layout & paint
│   ├── nib-ui/                  # window, toolbar, panels, dialogs, command palette
│   ├── nib-fonts/                # font enumeration, embedding, installation
│   └── nib-plugins/             # WASM host, permission gate, plugin API impl
├── plugins-sdk/                 # PUBLIC crate: plugin-facing API + docs + examples
│   └── examples/
│       ├── word-count-status/
│       └── markdown-import/
├── docs/
│   ├── PROJECT_SPEC.md          # this file — keep it in the repo
│   └── PROGRESS.md              # Claude Code updates this as phases complete
└── tests/
    └── docx-fidelity/           # round-trip test corpus (real .docx samples)
```

---

## 4. Core UX Requirements (Non-Negotiable)

### 4.1 Selection & Mouse Behavior — Full Spec

This is the bug you specifically flagged, and it's worth being exact about — "just don't deselect" isn't specific enough to build against.

**The bug, technically:** naive implementations track selection purely from `mousemove`/`mouseup` screen coordinates. If the mouse button is released outside the window, the app briefly loses focus mid-drag, or the cursor crosses a monitor boundary, the "final" position never registers correctly — the app clears the selection, freezes it mid-drag, or misreads the release as a click on something else.

**Required behavior:**
1. **Capture the pointer on mouse-down inside text** (`SetCapture` in Win32). While captured, the app keeps receiving `mousemove` and the eventual `mouseup` *even if the cursor leaves the window or the monitor*. This alone fixes most of the bug.
2. **Drag threshold:** don't enter "selecting" mode on mouse-down alone — wait until the pointer has moved roughly 4px from the down-point. Below that, it's a click (place cursor); above it, it's a drag (select). This prevents accidental micro-selections from an unsteady click.
3. **Selection is state, not a mouse position.** Once selecting, the range lives in the document model (start offset, end offset), updated on every `mousemove` while captured, clamped to the nearest valid text position if the cursor is outside the text area. It does **not** get cleared by `mouseup` itself, wherever that happens.
4. **Release the capture on `mouseup`**, finalize the selection, and stop there. The selection stays exactly as it was at release.
5. **Only a genuinely new, distinct mouse-down elsewhere** clears or replaces the existing selection — never a drag continuation, never a focus change. Specifically:
   - Opening a dialog (font picker, color picker) does **not** clear the selection — the selection is what that dialog will act on.
   - Losing window focus (Alt-Tab away and back) does **not** clear the selection.
   - Scrolling (wheel or autoscroll during a drag) does **not** clear the selection.
6. **Autoscroll:** if the pointer drags past the top/bottom of the visible viewport while still captured, scroll smoothly and keep extending the selection — don't require release-and-redrag.
7. Standard modifiers work as expected: `Shift+click` extends from the existing anchor; `Shift+Arrow` extends by character/line; `Ctrl+Shift+Arrow` extends by word; double-click selects the word under the cursor; triple-click selects the paragraph; `Ctrl+A` selects all.

**Acceptance criteria (test these explicitly):**
- [ ] Select text, drag outside the window bounds, release — selection is exactly what was visually highlighted at release.
- [ ] Select text, then open the font-color dialog — selection is still visibly highlighted and still what gets colored.
- [ ] Select text, Alt-Tab away and back — selection persists.
- [ ] Start a drag-select, move above the top of the document — selection extends to document start, no crash, no scroll flicker.
- [ ] Rapid small mouse jitter on a single click does not produce an accidental 1-character selection.

### 4.2 Visual & Interaction Design Direction

- **Default toolbar:** one clean row — file actions, undo/redo, bold/italic/underline, font + size pickers, text color, alignment, lists. Everything else lives in a **command palette** (`Ctrl+Shift+P`, searchable, fuzzy-matched) instead of a busy ribbon. This is the single biggest lever for "modern and simple": Word looks complex because *everything* is visible at once. Nib stays clean by hiding the long tail behind search — the way VS Code, Linear, Notion, and Raycast do.
- **Optional left sidebar:** document outline (heading tree) for navigation, toggleable, off by default.
- **Status bar:** word/character count, page X of Y, zoom.
- **Motion:** fast, small, functional only — panel slides and button feedback under ~180ms. No decorative animation; motion should never make the app feel slower than it is.
- **Theme:** light/dark, one accent color, flat iconography, generous whitespace. UI font: Segoe UI Variable (Win11) with Segoe UI fallback.
- **Empty/error/loading states are designed, not defaults:** a corrupted `.docx` should produce a clear, specific error ("this file's `document.xml` couldn't be parsed — it may be corrupted or password-protected"), never a silent failure or crash.

### 4.3 Performance Targets (Concrete, Testable)

| Metric | Target |
|---|---|
| Cold start → visible, editable window | < 300ms |
| Open a typical 10-page `.docx` | < 150ms |
| Keystroke → pixel on screen | < 16ms (ideally < 8ms) |
| Scroll a 500+ page document | Smooth, constant frame time — never lay out/paint more than viewport + small buffer |
| Save | Async, never blocks typing |

---

## 5. Feature Roadmap (Phased)

*Each phase should be fully working and tested before the next starts — see Section 10.*

### Phase 0 — Foundation
- Cargo workspace scaffolded exactly as in Section 3
- Win32 window + message loop (`windows-rs`)
- Direct2D device & render target
- Minimal DirectWrite text rendering (prove the pipeline with one hardcoded styled string)
- App icon embedded into the `.exe` (see Section 8)
- Git repo initialized; `docs/PROGRESS.md` started

### Phase 1 — MVP Editable Document
- `ropey`-backed text buffer wired into the `Document/Paragraph/Run` model
- Cursor rendering + blink
- **Mouse selection exactly per Section 4.1 — not deferred, not simplified**
- Keyboard navigation: arrows, Home/End, Ctrl+Arrow (word jump), Page Up/Down
- Inline formatting: bold, italic, underline, strikethrough
- Font family/size/color per run
- Paragraph alignment: left/center/right/justify
- Undo/redo (command stack)
- Open/Save: `.txt`, and a *lossless-for-this-feature-set* minimal `.docx` (single section, paragraphs + runs, the formatting above)
- File association registered (`.docx` shows "Open with Nib"; a dev-time registry entry, replaced by proper installer registration at ship time)
- Toolbar: bold/italic/underline, font picker, size picker, color picker, alignment
- Title bar: filename + modified indicator

### Phase 2 — Core Word Processing
- Full `.docx` fidelity for: tables, inline images, bulleted/numbered/multilevel lists, headers/footers, page size/margins/orientation, section breaks, page breaks, line & paragraph spacing, indentation (first-line, hanging, left/right)
- Paragraph & character **Styles** (Heading 1/2/3, Normal, etc.) with a style picker
- Find & replace — plain text and regex, match-case, whole-word
- Word/character/paragraph count, reading-time estimate
- Print (Windows print dialog) + PDF export (prototype against `rdocx` first — see Section 1)
- **Zoom control + Print-Layout view** — this becomes the default view once Phase 2 builds it, replacing Phase 1's continuous, edge-to-edge layout. Concretely:
  - The document renders as a **white page sized to its real page dimensions** — driven by the document's *actual* page size, margins, and orientation (from its `sectPr`), not a fixed guess. A Letter-portrait doc and an A4-landscape doc render as physically different sheets.
  - Each page sits on a **neutral gray canvas** with a **subtle drop shadow**, so it reads as a distinct physical sheet rather than a bare text area.
  - Body content lays out **inside the page's real margins**.
  - **Multiple pages stack vertically**, with a visible gap between consecutive pages.
  - **Zoom changes the on-screen size only, never the proportions** — the page keeps its true aspect ratio; zoom is a pure scale factor applied to the rendered page, not a text reflow.
- Ruler + tab stops

### Phase 3 — Advanced Editing & Review
- Track changes (insert/delete/format changes, author + timestamp, accept/reject)
- Comments, threaded, anchored to text ranges
- Auto-generated, clickable, updateable Table of Contents from heading styles
- Bookmarks & cross-references
- Hyperlinks (insert/edit, Ctrl+click to follow)
- Footnotes & endnotes
- Multi-column layout, text wrap around images
- Headers/footers: different first page, odd/even
- Watermarks, page borders
- Spell check (`spellbound` — see Section 1)
- Autocorrect: common typo fixes, smart quotes

### Phase 4 — Fonts, Color & Personalization
*(this is the "font addon" feature you called out — it's a built-in core feature, not a plugin)*
- **Font manager panel:** every installed system font, live preview, search/filter, favorites
- **Install new font:** drag a `.ttf`/`.otf` onto the app, or use "Manage Fonts" → installs per-user (no admin elevation required) via `AddFontResourceEx` + system notification
- **Font embedding:** documents can embed the fonts they use directly in the saved `.docx`, so they render correctly on machines that don't have that font — a real OOXML feature, worth implementing properly
- Missing-glyph fallback chain (DirectWrite handles most of this; configure the fallback list)
- **Color:** full picker (RGB/HSV/hex), theme swatches, recently-used colors, text highlight color, eyedropper (pick color from anywhere on screen)
- App theme: light/dark + accent color
- Starter templates (blank, letter, resume, report) on the New Document screen

### Phase 5 — Plugin SDK (Full, Sandboxed) — see Section 7
- WASM host via `wasmtime`, using the Component Model + WIT interface definitions
- Manifest format + explicit, per-capability permission model
- Plugin API v1: read document, (permissioned) write document, register commands, register import/export handlers, declarative UI panels, event hooks
- Local plugin folder (`%APPDATA%\Nib\plugins`) with a "Manage Plugins" panel (enable/disable, inspect requested permissions)
- Two reference plugins shipped: word-count-in-status-bar, Markdown import
- API versioning so old plugins don't break on host updates

### Phase 6 — Performance, Polish & Packaging
- Virtualized page rendering (only lay out/paint visible pages + buffer)
- Fully async file I/O
- Autosave + crash recovery (periodic snapshot, restore-on-crash prompt)
- Multi-window support (separate top-level windows per document — no MDI child windows)
- Command palette fully wired to every feature
- Fully remappable keyboard shortcuts
- Jump list (recent files on taskbar right-click)
- Fast-open path benchmarked end-to-end (double-click `.docx` in Explorer → editable window, timed)
- MSI installer (`cargo-wix`), icon everywhere (exe, installer, jump list), code-signing noted as a pre-launch requirement (avoids SmartScreen warnings — needs a certificate, budget for it before any public release)

### Phase 7 — Explicitly Out of Scope (for now)
Real-time collaboration, cloud sync, mobile companion, AI writing assistance, equation editor, mail merge, legacy binary `.doc` support (pre-2007 OLE format — a different, older format from `.docx`; only worth doing if you actually have old `.doc` files to open), VBA/macro compatibility (a full legacy scripting runtime — not a realistic target). None of these block anything above; they're deferred so scope doesn't creep in silently.

---

## 6. `.docx` / OOXML Implementation Notes

`.docx` is a zip archive of XML parts — `word/document.xml` (the content), `word/styles.xml`, `word/fontTable.xml`, `[Content_Types].xml`, and others. It's an open, documented standard — **ECMA-376 / ISO-IEC 29500** — worth having open as a reference during `nib-docx` development.

Build `nib-docx` as: `zip` crate for the container, `quick-xml` for streaming parse/write of each part, mapped to and from the `nib-core` Document model. Use `docx-rs` as a reference implementation and possibly a literal starting point — it already has example coverage of tables, images, headers/footers, footnotes, bookmarks, numbering, and TOC generation, so don't reinvent that groundwork from scratch.

**Fidelity strategy:** don't aim for "every obscure OOXML feature" in v1. Define "good enough" explicitly as: text, all Phase 1–2 formatting, tables, images, lists, headers/footers, styles. Build a **round-trip fidelity test suite**: collect real sample `.docx` files (plain letter, doc-with-table, doc-with-image), and assert `open → save → reopen` produces a semantically equivalent document — not byte-identical (Word and Nib will differ in incidental whitespace/XML formatting, that's fine), but matching in rendered content and formatting. This suite is what actually earns "open any Word file" as a true claim, so treat it as a first-class deliverable, not an afterthought.

---

## 7. Plugin SDK — Full Detail

Since you want a real SDK with sandboxed third-party extensions, here's the concrete shape.

**Sandboxing model:** WASM via `wasmtime`, using its **Component Model** with **WIT** (WebAssembly Interface Types) to define the host/plugin boundary, rather than raw host-function imports. This is the current best-practice pattern for exactly this use case: you define the plugin interface once in a `.wit` file, `wasmtime::component::bindgen!` generates typed Rust bindings for the host side, and plugin authors get a typed, documented API instead of guessing at raw memory-passing conventions.

The security model is structural, not just convention: a WASM component has *zero* ambient access to the host filesystem, network, or memory outside its own linear memory — it can only do what the host explicitly exposes. If a plugin's manifest doesn't request (and the user doesn't grant) filesystem access, the host simply never wires up that capability for that plugin's instance. There's no API surface to attack because it was never linked in.

**Manifest** (`manifest.toml`, ships alongside `plugin.wasm`):
```toml
[plugin]
name = "word-count-status"
version = "0.1.0"
api_version = "1"
author = "you"
description = "Live word count in the status bar"
entry = "plugin.wasm"

[permissions]
read_document = true
write_document = false
network = false
filesystem = false

[ui]
status_bar_widget = true
```

**API surface, v1** (defined as a WIT interface, exposed to plugins as typed Rust bindings):
- `read-document()` — current doc's text/structure (or just the selection, if scoped)
- `write-document(ops)` — apply a batch of edit operations, gated by the `write_document` permission
- `register-command(name, callback)` — adds an entry to the command palette, optionally a toolbar button
- `register-format-handler(extension, import-fn, export-fn)` — new file formats
- `register-ui-panel(schema)` — plugins describe panels/dialogs via a small **declarative** schema (labels, inputs, buttons) that the *host* renders natively. Plugins never get raw Direct2D drawing access — that would break the sandbox model entirely. This is the same shape as how Figma or Raycast plugins work: describe the UI, the host paints it.
- Event hooks: `on-document-open`, `on-before-save` (e.g. for validation plugins), `on-selection-changed`

**Distribution (v1):** local folder only — `%APPDATA%\Nib\plugins\<plugin-name>\`, drop in `plugin.wasm` + `manifest.toml`, restart or hot-reload. A "Manage Plugins" panel lists installed plugins, their requested permissions in plain language, and an enable/disable toggle. A signed plugin registry/marketplace is a reasonable Phase 7+ idea, not needed for v1.

**Plugin language:** WASM (and the Component Model) is language-agnostic, but since you already have Rust set up, the natural first-class path is Rust compiled via `cargo-component` against the `plugins-sdk` crate, which wraps the generated WIT bindings in a normal-looking Rust API. Ship both example plugins (word-count-status, Markdown import) specifically so the API is proven end to end, not just designed on paper.

---

## 8. App Icon

- **Direction:** simple, geometric mark — legible at 16px (taskbar), clean up to 256px (installer). Suggest a minimal pen-nib or folded-page glyph in the app's accent color, matching the flat/modern UI direction — no gradients, no skeuomorphism.
- **Required sizes** (packed into one multi-res `.ico`): 16×16, 24×24, 32×32, 48×48, 256×256
- **Pipeline:** design as SVG (source of truth) → rasterize to each PNG size (`resvg` crate) → pack into `.ico` (`ico` crate or `image` crate) → embed via `build.rs` + `winres` so it shows in the taskbar, Explorer, and Alt-Tab.
- Decide whether Nib-created `.docx` files get their own file-type icon (a Nib-branded doc icon) or inherit the generic Word icon — recommend giving Nib its own; it reinforces "this file opens in Nib" at a glance in Explorer.
- *(Happy to mock up an actual icon concept as a follow-up if useful — just ask.)*

---

## 9. Testing & Quality Strategy

- Standard unit tests per crate (`nib-core` document operations, `nib-docx` parse/write round-trips)
- The `.docx` fidelity suite from Section 6 — a release gate, not a nice-to-have
- The Section 4.1 selection acceptance checklist — walk it manually after every change that touches input handling
- Performance benchmarks (cold start, keystroke latency, large-doc scroll) tracked over time so regressions are visible immediately, not discovered three phases later

---

## 10. Suggested Working Process for Claude Code

This project is too large for one sitting — it will span many sessions. Recommended discipline:

1. **One phase at a time**, in order. Don't let scope creep pull work from Phase 4 into a Phase 1 session.
2. **Before starting a phase**, restate the plan for it in a few sentences — a cheap checkpoint that catches misunderstandings early.
3. **After finishing a phase**, run `cargo build` + `cargo test`, fix what's broken, then report status: what works, what's stubbed, what needs manual testing.
4. **Keep `docs/PROGRESS.md` current** — what's done, what's in progress, any deviation from this spec and why.
5. Treat Section 4.1 and the permission model in Section 7 as **hard requirements**, not things to simplify "for now."

---

*This document lives at `docs/PROJECT_SPEC.md` — keep it in the repo so it survives across every future session.*
