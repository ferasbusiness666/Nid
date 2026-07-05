# Nib — Progress Log

Working log per PROJECT_SPEC §10. One phase at a time; each entry records what
works, what's stubbed, and any deviation from the spec with reasoning.

## Phase status

| Phase | Status |
|---|---|
| 0 — Foundation | ✅ Done (awaiting on-Windows visual verification) |
| 1 — MVP editable document | ⏳ Not started |
| 2 — Core word processing | ⏳ Not started |
| 3 — Advanced editing & review | ⏳ Not started |
| 4 — Fonts, color & personalization | ⏳ Not started |
| 5 — Plugin SDK | ⏳ Not started |
| 6 — Performance, polish & packaging | ⏳ Not started |

---

## Phase 0 — Foundation (2026-07-05)

### Done

- **Cargo workspace** exactly per spec §3: `app/` (binary `nib.exe`),
  `crates/nib-{core,docx,formats,render,ui,fonts,plugins}`, `plugins-sdk/`,
  `docs/`, `tests/docx-fidelity/`. Rust 2024 edition, resolver 3.
- **Win32 window + message loop** (`nib-ui`): class registration,
  `WM_PAINT`/`WM_SIZE`/`WM_DPICHANGED`/`WM_DESTROY`, per-monitor-V2 DPI
  awareness, window state owned via `GWLP_USERDATA`, fatal startup errors
  surfaced in a `MessageBoxW` (release builds have no console).
- **Direct2D + DirectWrite pipeline** (`nib-render`): factories, an
  `ID2D1HwndRenderTarget` with device-lost (`D2DERR_RECREATE_TARGET`)
  recovery, and one hardcoded `IDWriteTextLayout` proving per-range styling —
  mixed size, semibold/bold, italic, and accent color via
  `SetDrawingEffect` — the same mechanism document runs will use in Phase 1.
  Layout wrap box tracks client size and DPI (pixels → DIPs).
- **App icon** (spec §8): `app/resources/app.svg` (source of truth) →
  `resvg` rasterization → multi-res `app.ico` (16/24/32/48 BMP + 256 PNG)
  via `cargo run -p nib-app --example gen_icon`; embedded together with
  version info by `app/build.rs` (`winresource`), and loaded as the window
  class icon at runtime (with stock-icon fallback).
- **Docs**: spec committed at `docs/PROJECT_SPEC.md`; this log started.

### Verified

Built in a Linux container (no Windows machine in this environment), so:

- `cargo build` + `cargo test` on the host — green (3 unit tests; the
  Windows-only code is cfg-gated so platform-neutral crates stay testable
  anywhere).
- `cargo check --target x86_64-pc-windows-msvc` — the full Windows code
  type-checks clean, zero warnings.
- `cargo build --target x86_64-pc-windows-gnu --release` — links a real
  `nib.exe` (~430 KB) via MinGW; `.rsrc` section confirmed to contain the
  `nib_app_icon` icon group and `VS_VERSION_INFO`.

### Needs manual testing on Windows

1. `cargo run` (or run the cross-built exe): a window titled "Nib" opens,
   dark background, demo text with a large indigo semibold "Nib" title and
   bold/italic/accent-colored words.
2. Resize: text rewraps to the window width, no flicker, no artifacts.
3. Move between monitors with different scale factors: text stays crisp and
   the window keeps its physical size (`WM_DPICHANGED` path).
4. Taskbar, Alt-Tab, title bar, and Explorer all show the nib icon.
5. Minimize/restore works; closing the window exits the process cleanly.

### Deviations & judgment calls (spec §10.4)

- **`ID2D1HwndRenderTarget`** rather than a D3D11 swapchain +
  `ID2D1DeviceContext`: the simplest correct Phase 0 bootstrap; the upgrade
  path (flip-model presentation, needed at the earliest for Phase 6 perf
  work) is contained inside `nib-render/src/backend.rs`.
- **windows-rs 0.62 API drift** (spec §1 said to verify): `D2D_POINT_2F` is
  gone — Direct2D point params are now `windows_numerics::Vector2` (added
  `windows-numerics 0.3` as a dependency); `D2DERR_RECREATE_TARGET` moved to
  `Win32::Foundation`; `Error::from_win32()` is now `Error::from_thread()`.
- **Icon generator lives as a cargo example** (`app/examples/gen_icon.rs`,
  dev-dependencies only) instead of inside `build.rs`: keeps `resvg` out of
  every app build while keeping the SVG→ICO pipeline reproducible in-repo.
  The committed `.ico` is the build input; regenerate after editing the SVG.
- **Placeholder icon shape** is functional but reads a bit "map-pin";
  a proper mark design is an open follow-up (spec §8 anticipates this).
- **`windows_subsystem = "windows"` only in release** — debug builds keep a
  console so `eprintln!` diagnostics are visible during development.

### Crate versions verified on crates.io (2026-07-05)

| Crate | Version used | Note |
|---|---|---|
| `windows` | 0.62.2 | max stable |
| `windows-numerics` | 0.3.1 | required by D2D point params |
| `winresource` | 0.1.31 | maintained `winres` successor (spec §1 "or current equivalent") |
| `resvg` | 0.47.0 | icon pipeline only (dev-dep) |
| `ico` | 0.5.0 | icon pipeline only (dev-dep) |
| `ropey` | 1.6.1 | noted for Phase 1 — re-verify then |

### Stubbed / not started

- `nib-core`, `nib-docx`, `nib-formats`, `nib-fonts`, `nib-plugins`,
  `plugins-sdk` are documented placeholder crates (workspace shape is final,
  contents arrive in their phases).
- No input handling yet — mouse/keyboard (and the §4.1 selection model, a
  hard requirement) is Phase 1.
- File association registration: Phase 1 per spec §5.

---

## Next: Phase 1 — MVP editable document (awaiting go-ahead)

Plan sketch to sanity-check before building: `ropey` buffer +
`Document/Section/Paragraph/Run` tree + command-pattern undo in `nib-core`;
caret + §4.1-exact mouse selection (SetCapture, 4px drag threshold,
selection-as-document-state) and keyboard nav in `nib-ui`; per-run
bold/italic/underline/strikethrough, font/size/color, paragraph alignment;
DirectWrite layout driven by the document in `nib-render`; `.txt` +
minimal-lossless `.docx` open/save routed exclusively through `nib-core`;
toolbar + title-bar modified indicator; dev-time `.docx` "Open with Nib"
registry entry.
