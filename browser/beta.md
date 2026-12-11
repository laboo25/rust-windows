# Kestrel Browser — Beta Roadmap (`0.2.0-beta.1`)

All main browser engineering lives in `browser/` (Rust + Bundled Chromium/CEF).

## Beta Phases

### Phase 1: Bundled Chromium/CEF Engine & Runtime Packaging (`0.2.0-beta.1`) — Active
- Replaced system WebView2 dependency (`wry`) with bundled **Chromium Embedded Framework (`cef` / `libcef.dll`)** inside `browser/`.
- Embedded `tao` frameless DWM/Mica host window with `kestrel.ico` + `kestrel-64.rgba` taskbar icon and loopback HTTP IPC (`127.0.0.1`) serving Rust-rendered Chrome UI (`ui-tokens` + `global.css`).
- Bundled full Chromium/CEF binaries (`libcef.dll`, `chrome_elf.dll`, `icudtl.dat`, `v8_context_snapshot.bin`, `.pak`, `locales/`) directly into both Portable `.zip` and NSIS Setup `.exe`.

### Phase 2: Chrome Web Store CRX3 & Unpacked Extensions (`0.2.0-beta.1`) — Active
- Pure-Rust Chrome Web Store `.crx` downloader (`ureq`), CRX2/CRX3 header parser, and ZIP unpacker (`zip`) inside `crates/modules-builtin`.
- Supports installing extensions from Chrome Web Store URLs/IDs or local unpacked `manifest.json` folders and loading them into the bundled Chromium `RequestContext`.
- Live Extension Box UI (`panel.toggle`) and `kestrel://extensions` manager with active Chrome Web Store page detection.

### Phase 3: Beta Stabilization & Release Automation (`0.2.0-beta.2+`)
- Verify Windows `x86_64-pc-windows-msvc` CI build, Clippy, tests, and bundled Portable + Setup EXE release artifacts.
- Harden extension popup surfaces, download resume, and multi-tab memory management before `1.0.0`.
