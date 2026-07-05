# Nib

A ground-up, native Windows word processor written in Rust: real `.docx`
compatibility, a modern minimal UI, a sandboxed WASM plugin SDK, and speed as a
first-class feature.

- **Full specification:** [`docs/PROJECT_SPEC.md`](docs/PROJECT_SPEC.md)
- **Build status / phase log:** [`docs/PROGRESS.md`](docs/PROGRESS.md)

## Building

Nib targets Windows (Win32 + Direct2D + DirectWrite via
[`windows-rs`](https://github.com/microsoft/windows-rs)).

On Windows:

```
cargo run --release
```

On a non-Windows host the platform-neutral crates (`nib-core`, `nib-docx`,
`nib-formats`, `plugins-sdk`) still build and test natively, and the full app
cross-compiles:

```
# type-check everything against the MSVC target
cargo check --target x86_64-pc-windows-msvc

# produce a runnable nib.exe (needs mingw-w64)
cargo build --target x86_64-pc-windows-gnu --release
```

## Workspace layout

See `docs/PROJECT_SPEC.md` §3. In short: `app/` is the binary,
`crates/nib-*` are the subsystem crates (document model, docx I/O, rendering,
UI, fonts, plugin host), and `plugins-sdk/` is the public plugin-facing API.

## App icon

`app/resources/app.svg` is the source of truth. Regenerate
`app/resources/app.ico` (16/24/32/48/256 px) with:

```
cargo run -p nib-app --example gen_icon
```

`app/build.rs` embeds the `.ico` and version info into `nib.exe` on Windows
builds.
