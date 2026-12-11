# Kestrel Browser (`browser/`) — Primary Rust Project

Native custom-UI Windows Chromium browser written in **Rust** with **bundled Chromium/CEF** (`browser/` is the main codebase; the root Next.js/React directory is strictly an interactive preview simulator).

- **Version**: `0.2.0-beta.1` (`browser/VERSION`, `browser/beta.md`)
- **Bundled Chromium Engine**: Ships complete Chromium/CEF runtime (`libcef.dll`, `chrome_elf.dll`, `icudtl.dat`, `v8_context_snapshot.bin`, `.pak`, `locales/`) inside both Portable ZIP and Setup EXE—zero reliance on system WebView2.
- **Chrome Web Store & Unpacked Extensions**: Pure-Rust `.crx` (CRX2/CRX3) downloader & unpacker (`ureq` + `zip`) + `manifest.json` loader via `RequestContext::load_extension` in Extension Box (`kestrel://extensions`).
- **App Icon & Windows Branding**: Embedded `assets/kestrel.ico` via `winresource` (`build.rs`), runtime `tao` taskbar icon (`assets/kestrel-64.rgba`), and titlebar/Start page branding (`assets/kestrel-32.b64`).
- **Tab Islands & Navigation**: Color-coded collapsible Tab Islands, Navigation Panel (`← / → / ↻ / ⌂`), URL Box with security/protocol badges (`HTTPS` / `Private` / `Kestrel`), Bookmarks Bar, Private tabs, Reopen Closed Tab, Zoom, and Find-in-Page.
- **Extension Box & App Control Panel**: Docked right side-panel hosting **Extension Box** (`extension.*` + Chrome Web Store CRX install) and **App Control Panel** (theme, vertical rail, split view, bookmarks bar, zoom, history, downloads, settings, DevTools `F12`).
- **Rust Styling & UI Package (`crates/ui-tokens`)**: `lightningcss` + `palette` + `maud` compiling `browser/ui/styles/global.css`.
- **Portable + Setup EXE Auto-Release**: `.github/workflows/cargo-ci.yml` and `.github/workflows/release.yml` build `kestrel-browser-windows-x64-v0.2.0-beta.1-portable.zip` and NSIS `kestrel-browser-windows-x64-v0.2.0-beta.1-setup.exe` automatically to GitHub Releases.
