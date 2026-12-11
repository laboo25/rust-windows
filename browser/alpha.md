# Kestrel Browser — Alpha Roadmap (`0.1.0-alpha.5`)

All main browser engineering lives in `browser/` (Rust + Windows Chromium).

## Alpha Phases

### Phase 1: Core Registry & Version Sync (`0.1.0-alpha.1`) — Complete
- Trait-based `ModuleRegistry` (`BrowserModule`, `UiSlot`, command dispatch).
- Single version source (`browser/VERSION`) synced to Cargo, UI chrome, and GitHub release artifacts.

### Phase 2: Windows Chromium Multi-WebView & IPC (`0.1.0-alpha.2`–`0.1.0-alpha.3`) — Complete
- Dedicated Chrome UI WebView + isolated Chromium child WebViews per tab (`wry::build_as_child` + `tao`).
- Asynchronous IPC command loop, popup interception, live document title sync, and tracker blocking.

### Phase 3: Essential Browser Features, App Icon & Native Styling (`0.1.0-alpha.4`–`0.1.0-alpha.5`) — Complete
- `lightningcss` + `palette` + `maud` Rust styling engine with single `browser/ui/styles/global.css`.
- Embedded Windows App Icon (`assets/kestrel.ico`, `build.rs`, `tao::window::Icon`), collapsible color-coded **Tab Islands**, **Navigation Panel**, **URL Box** with security badges, docked **Extension Box**, and **App Control Panel**.
- Persistent Bookmarks & Bookmarks Bar, Browsing History (excluding private tabs), Download Manager, Settings (`DuckDuckGo`/`Startpage`/`Wikipedia`/`GitHub`), Private/Incognito tabs, Reopen Closed Tab, Page Zoom, Find-in-Page, DevTools (`F12`), Vertical Tab Rail, and Split View.

### Phase 4: GitHub Actions Cargo CI, Setup EXE & Release Automation (`0.1.0-alpha.5`) — Complete
- Verified `browser/` paths in `.github/workflows/cargo-ci.yml` and `.github/workflows/release.yml`.
- Automated Windows `x86_64-pc-windows-msvc` release build + open-source NSIS installer (`kestrel-setup.nsi`) + SHA-256 + GitHub Release publishing (`kestrel-browser-windows-x64-v0.1.0-alpha.5-portable.zip` & `kestrel-browser-windows-x64-v0.1.0-alpha.5-setup.exe`).

---

## Transition Gate to Beta
All Alpha phases (1–4) in `browser/alpha.md` are complete and verified on CI. Active development has moved to `browser/beta.md` (`0.2.0-beta.1`).
