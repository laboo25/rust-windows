use core_registry::{ModuleManifest, APP_VERSION};
use lightningcss::{
    printer::PrinterOptions,
    stylesheet::{MinifyOptions, ParserOptions, StyleSheet},
    targets::{Browsers, Targets},
};
use maud::{html, Markup, PreEscaped, DOCTYPE};
use palette::{color_difference::Wcag21RelativeContrast, Srgb};
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use thiserror::Error;

const APP_ICON_BASE64: &str = include_str!("../../../assets/kestrel-32.b64");

pub fn app_icon_data_uri() -> String {
    format!("data:image/png;base64,{APP_ICON_BASE64}")
}

#[derive(Debug, Error)]
pub enum StylingError {
    #[error("failed to parse global stylesheet: {0}")]
    CssParse(String),
    #[error("failed to minify stylesheet: {0}")]
    CssMinify(String),
    #[error("failed to emit compiled CSS: {0}")]
    CssPrint(String),
    #[error("invalid hex color token '{0}'")]
    InvalidColor(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    MicaLight,
    ObsidianDark,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabIslandView {
    pub id: u64,
    pub name: String,
    pub color: String,
    pub collapsed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChromeTabView {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub pinned: bool,
    pub is_private: bool,
    pub active: bool,
    pub split: bool,
    pub island_id: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookmarkView {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryView {
    pub title: String,
    pub url: String,
    pub visited_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadView {
    pub url: String,
    pub path: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionView {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub enabled: bool,
    #[serde(default)]
    pub path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChromeRenderInput {
    pub mode: ThemeMode,
    pub tabs: Vec<ChromeTabView>,
    pub islands: Vec<TabIslandView>,
    pub active_url: String,
    pub active_title: String,
    pub active_bookmarked: bool,
    pub is_private_active: bool,
    pub can_back: bool,
    pub can_forward: bool,
    pub zoom_percent: u32,
    pub vertical_tabs: bool,
    pub split_active: bool,
    pub show_bookmarks_bar: bool,
    pub bookmarks: Vec<BookmarkView>,
    pub blocked_count: u64,
    pub active_panel: Option<String>,
    pub extensions_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SidePanelRenderInput {
    pub mode: ThemeMode,
    pub panel: String,
    pub active_url: String,
    pub zoom_percent: u32,
    pub vertical_tabs: bool,
    pub split_active: bool,
    pub show_bookmarks_bar: bool,
    pub block_trackers: bool,
    pub blocked_count: u64,
    pub search_engine: String,
    pub extensions: Vec<ExtensionView>,
    pub manifests: Vec<(ModuleManifest, bool)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InternalPageData {
    pub mode: ThemeMode,
    pub url: String,
    pub manifests: Vec<(ModuleManifest, bool)>,
    pub extensions: Vec<ExtensionView>,
    pub bookmarks: Vec<BookmarkView>,
    pub history: Vec<HistoryView>,
    pub downloads: Vec<DownloadView>,
    pub search_engine: String,
    pub show_bookmarks_bar: bool,
    pub block_trackers: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiTokens {
    pub version: String,
    pub mode: ThemeMode,
    pub canvas_bg: &'static str,
    pub surface_bg: &'static str,
    pub surface_elevated: &'static str,
    pub border_hairline: &'static str,
    pub text_primary: &'static str,
    pub text_muted: &'static str,
    pub accent_primary: &'static str,
    pub radius_window_px: u8,
    pub radius_tab_px: u8,
    pub titlebar_height_px: u8,
}

impl UiTokens {
    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::MicaLight => Self {
                version: APP_VERSION.to_string(),
                mode,
                canvas_bg: "#F3F5F8",
                surface_bg: "#FFFFFF",
                surface_elevated: "#F8FAFC",
                border_hairline: "rgba(15, 23, 42, 0.09)",
                text_primary: "#0F172A",
                text_muted: "#475569",
                accent_primary: "#0067C0",
                radius_window_px: 12,
                radius_tab_px: 8,
                titlebar_height_px: 40,
            },
            ThemeMode::ObsidianDark => Self {
                version: APP_VERSION.to_string(),
                mode,
                canvas_bg: "#0F141C",
                surface_bg: "#161D28",
                surface_elevated: "#1E2634",
                border_hairline: "rgba(248, 250, 252, 0.09)",
                text_primary: "#F1F5F9",
                text_muted: "#94A3B8",
                accent_primary: "#38BDF8",
                radius_window_px: 12,
                radius_tab_px: 8,
                titlebar_height_px: 40,
            },
        }
    }

    pub fn verify_wcag_aa_contrast(&self) -> Result<bool, StylingError> {
        let bg: Srgb<f32> = Srgb::<u8>::from_str(self.surface_bg)
            .map_err(|_| StylingError::InvalidColor(self.surface_bg.to_string()))?
            .into_format();
        let fg: Srgb<f32> = Srgb::<u8>::from_str(self.text_primary)
            .map_err(|_| StylingError::InvalidColor(self.text_primary.to_string()))?
            .into_format();
        Ok(bg.has_min_contrast_text(fg))
    }
}

fn chromium_targets() -> Targets {
    Targets::from(Browsers {
        chrome: Some(120 << 16),
        ..Browsers::default()
    })
}

pub fn compile_global_stylesheet(raw_css: &str) -> Result<String, StylingError> {
    let mut stylesheet = StyleSheet::parse(raw_css, ParserOptions::default())
        .map_err(|e| StylingError::CssParse(e.to_string()))?;

    stylesheet
        .minify(MinifyOptions {
            targets: chromium_targets(),
            ..MinifyOptions::default()
        })
        .map_err(|e| StylingError::CssMinify(e.to_string()))?;

    let emitted = stylesheet
        .to_css(PrinterOptions {
            minify: true,
            targets: chromium_targets(),
            ..PrinterOptions::default()
        })
        .map_err(|e| StylingError::CssPrint(e.to_string()))?;

    Ok(emitted.code)
}

fn ipc_call(command: &str, args_json: &str) -> String {
    format!(
        "window.ipc.postMessage(JSON.stringify({{command:'{command}',args:{args_json}}}))"
    )
}

pub const KEYBOARD_SHORTCUTS_JS: &str = r#"
(function() {
  if (!window.ipc) {
    window.ipc = {
      postMessage: function(msg) {
        try {
          var port = window.__KESTREL_IPC_PORT || location.port;
          if (!port) return;
          fetch('http://127.0.0.1:' + port + '/ipc', {
            method: 'POST',
            mode: 'no-cors',
            headers: { 'Content-Type': 'text/plain' },
            body: msg
          });
        } catch(_) {}
      }
    };
  }
  if (window.__kestrelShortcutsBound) return;
  window.__kestrelShortcutsBound = true;
  document.addEventListener('keydown', function(e) {
    if (!window.ipc || typeof window.ipc.postMessage !== 'function') return;
    const mod = e.ctrlKey || e.metaKey;
    const key = (e.key || '').toLowerCase();
    if (mod && e.shiftKey && key === 't') {
      e.preventDefault(); window.ipc.postMessage(JSON.stringify({command:'tab.reopen_closed',args:{}}));
    } else if (mod && e.shiftKey && key === 'n') {
      e.preventDefault(); window.ipc.postMessage(JSON.stringify({command:'tab.create_private',args:{}}));
    } else if (mod && e.shiftKey && e.key === 'Tab') {
      e.preventDefault(); window.ipc.postMessage(JSON.stringify({command:'tab.prev',args:{}}));
    } else if (mod && e.key === 'Tab') {
      e.preventDefault(); window.ipc.postMessage(JSON.stringify({command:'tab.next',args:{}}));
    } else if (mod && key === 't') {
      e.preventDefault(); window.ipc.postMessage(JSON.stringify({command:'tab.create',args:{}}));
    } else if (mod && key === 'w') {
      e.preventDefault(); window.ipc.postMessage(JSON.stringify({command:'tab.close',args:{}}));
    } else if (mod && key === 'l') {
      e.preventDefault(); window.ipc.postMessage(JSON.stringify({command:'omnibox.focus',args:{}}));
    } else if (mod && key === 'f') {
      e.preventDefault(); window.ipc.postMessage(JSON.stringify({command:'find.focus',args:{}}));
    } else if (mod && key === 'd') {
      e.preventDefault(); window.ipc.postMessage(JSON.stringify({command:'bookmark.toggle_active',args:{}}));
    } else if (mod && key === 'r' || e.key === 'F5') {
      e.preventDefault(); window.ipc.postMessage(JSON.stringify({command:'tab.reload',args:{}}));
    } else if (mod && key === 'h') {
      e.preventDefault(); window.ipc.postMessage(JSON.stringify({command:'tab.navigate',args:{url:'kestrel://history'}}));
    } else if (mod && key === 'j') {
      e.preventDefault(); window.ipc.postMessage(JSON.stringify({command:'tab.navigate',args:{url:'kestrel://downloads'}}));
    } else if (mod && key === 'b') {
      e.preventDefault(); window.ipc.postMessage(JSON.stringify({command:'window.set_tab_layout',args:{}}));
    } else if (mod && (e.key === '=' || e.key === '+')) {
      e.preventDefault(); window.ipc.postMessage(JSON.stringify({command:'tab.zoom_in',args:{}}));
    } else if (mod && e.key === '-') {
      e.preventDefault(); window.ipc.postMessage(JSON.stringify({command:'tab.zoom_out',args:{}}));
    } else if (mod && e.key === '0') {
      e.preventDefault(); window.ipc.postMessage(JSON.stringify({command:'tab.zoom_reset',args:{}}));
    } else if (e.altKey && e.key === 'ArrowLeft') {
      e.preventDefault(); window.ipc.postMessage(JSON.stringify({command:'tab.back',args:{}}));
    } else if (e.altKey && e.key === 'ArrowRight') {
      e.preventDefault(); window.ipc.postMessage(JSON.stringify({command:'tab.forward',args:{}}));
    } else if (e.key === 'F12') {
      e.preventDefault(); window.ipc.postMessage(JSON.stringify({command:'window.devtools',args:{}}));
    }
  });
})();
"#;

pub fn render_brand_icon(size_px: u8) -> Markup {
    let icon_uri = app_icon_data_uri();
    let style = format!("width:{size_px}px;height:{size_px}px;");
    html! {
        img class="kestrel-app-icon" src=(icon_uri) alt="Kestrel Browser" style=(style);
    }
}

pub fn render_tab_chip(tab: &ChromeTabView) -> Markup {
    let base = if tab.active {
        "kestrel-tab-active"
    } else {
        "kestrel-tab-idle"
    };
    let class_name = if tab.is_private {
        format!("{base} kestrel-tab-private")
    } else {
        base.to_string()
    };
    let activate_js = ipc_call("tab.activate", &format!("{{id:{}}}", tab.id));
    let pin_js = format!(
        "event.preventDefault();{}",
        ipc_call("tab.pin", &format!("{{id:{}}}", tab.id))
    );
    let close_js = format!(
        "event.stopPropagation();{}",
        ipc_call("tab.close", &format!("{{id:{}}}", tab.id))
    );

    html! {
        div class=(class_name) onclick=(activate_js) oncontextmenu=(pin_js) title="Click to switch · Right-click to pin/unpin" {
            @if tab.is_private {
                span { "Private · " }
            }
            @if tab.pinned {
                span { "Pin · " }
            }
            span data-tab-title=(tab.id) { (tab.title) }
            @if !tab.pinned {
                button type="button" class="kestrel-tab-close" aria-label="Close tab" onclick=(close_js) { "×" }
            }
        }
    }
}

pub fn render_tab_strip_items(tabs: &[ChromeTabView], islands: &[TabIslandView]) -> Markup {
    html! {
        @for island in islands {
            @let island_tabs: Vec<&ChromeTabView> = tabs.iter().filter(|t| t.island_id == Some(island.id)).collect();
            @if !island_tabs.is_empty() {
                div class="kestrel-tab-island" style=(format!("border-color:{}", island.color)) {
                    button
                        type="button"
                        class="kestrel-island-pill"
                        style=(format!("background:{}", island.color))
                        title="Toggle Tab Island collapse"
                        onclick=(ipc_call("island.toggle_collapse", &format!("{{id:{}}}", island.id)))
                    {
                        (island.name)
                        @if island.collapsed {
                            " (" (island_tabs.len()) ")"
                        }
                    }
                    @for tab in &island_tabs {
                        @if !island.collapsed || tab.active {
                            (render_tab_chip(tab))
                        }
                    }
                    button
                        type="button"
                        class="kestrel-tab-close"
                        title="New tab inside this island"
                        onclick=(ipc_call("tab.create", &format!("{{island_id:{}}}", island.id)))
                    { "+" }
                }
            }
        }
        @for tab in tabs.iter().filter(|t| t.island_id.is_none()) {
            (render_tab_chip(tab))
        }
    }
}

fn omnibox_badge_label(url: &str, is_private: bool) -> &'static str {
    if is_private {
        "Private"
    } else if url.starts_with("kestrel://") {
        "Kestrel"
    } else if url.starts_with("https://") {
        "HTTPS"
    } else {
        "HTTP"
    }
}

pub fn render_omnibox_form(active_url: &str, is_private: bool) -> Markup {
    let badge = omnibox_badge_label(active_url, is_private);
    html! {
        form class="kestrel-omnibox" onsubmit="event.preventDefault(); const u = this.querySelector('input').value; window.ipc.postMessage(JSON.stringify({command:'tab.navigate',args:{url:u}}));" {
            span class="kestrel-omnibox-badge" { (badge) }
            input id="kestrel-omnibox-input" type="text" name="url" value=(active_url) aria-label="Address bar";
        }
    }
}

pub fn render_chrome_bar_html(compiled_css: &str, input: &ChromeRenderInput) -> String {
    let theme_attr = match input.mode {
        ThemeMode::MicaLight => "light",
        ThemeMode::ObsidianDark => "dark",
    };
    let vertical_cls = if input.vertical_tabs {
        "kestrel-icon-btn is-active"
    } else {
        "kestrel-icon-btn"
    };
    let split_cls = if input.split_active {
        "kestrel-icon-btn is-active"
    } else {
        "kestrel-icon-btn"
    };
    let bookmark_cls = if input.active_bookmarked {
        "kestrel-icon-btn is-active"
    } else {
        "kestrel-icon-btn"
    };
    let ext_cls = if input.active_panel.as_deref() == Some("extensions") {
        "kestrel-icon-btn is-active"
    } else {
        "kestrel-icon-btn"
    };
    let ctrl_cls = if input.active_panel.as_deref() == Some("controls") {
        "kestrel-icon-btn is-active"
    } else {
        "kestrel-icon-btn"
    };
    let toggle_bm_js = format!(
        "window.ipc.postMessage(JSON.stringify({{command:'bookmark.toggle',args:{{url:{},title:{}}}}}))",
        serde_json::to_string(&input.active_url).unwrap_or_else(|_| "\"\"".to_string()),
        serde_json::to_string(&input.active_title).unwrap_or_else(|_| "\"\"".to_string())
    );

    let doc: Markup = html! {
        (DOCTYPE)
        html lang="en" data-theme=(theme_attr) {
            head {
                meta charset="utf-8";
                link rel="icon" type="image/png" href=(app_icon_data_uri());
                style { (PreEscaped(compiled_css)) }
            }
            body {
                div class="kestrel-chrome-root" data-version=(APP_VERSION) {
                    header class="kestrel-titlebar" onmousedown="if(event.target===this||event.target.closest('.kestrel-brand-wrap')){window.ipc.postMessage(JSON.stringify({command:'window.drag',args:{}}));}" {
                        div class="kestrel-brand-wrap" {
                            (render_brand_icon(18))
                            span class="kestrel-brand" { "Kestrel " (APP_VERSION) }
                        }
                        @if !input.vertical_tabs {
                            div class="kestrel-tab-strip" {
                                (render_tab_strip_items(&input.tabs, &input.islands))
                                button type="button" class="kestrel-icon-btn" title="New Tab (Ctrl+T)" onclick=(ipc_call("tab.create", "{}")) { "+" }
                                button type="button" class="kestrel-icon-btn" title="Group active tab into a new Tab Island" onclick=(ipc_call("island.create", "{}")) { "+ Island" }
                                button type="button" class="kestrel-icon-btn" title="New Private Tab (Ctrl+Shift+N)" onclick=(ipc_call("tab.create_private", "{}")) { "Private" }
                                button type="button" class="kestrel-icon-btn" title="Reopen Closed Tab (Ctrl+Shift+T)" onclick=(ipc_call("tab.reopen_closed", "{}")) { "Reopen" }
                            }
                        } @else {
                            div class="kestrel-tab-strip" {
                                span class="kestrel-brand" { "Vertical Tab Rail Active" }
                            }
                        }
                        div class="kestrel-caption-group" {
                            button type="button" class="kestrel-caption-btn" aria-label="Minimize" onclick=(ipc_call("window.minimize", "{}")) { "—" }
                            button type="button" class="kestrel-caption-btn" aria-label="Maximize" onclick=(ipc_call("window.toggle_maximize", "{}")) { "□" }
                            button type="button" class="kestrel-caption-btn is-close" aria-label="Close" onclick=(ipc_call("window.close", "{}")) { "×" }
                        }
                    }
                    nav class="kestrel-toolbar" aria-label="Navigation panel and URL bar" {
                        div class="kestrel-nav-panel" {
                            button type="button" class="kestrel-icon-btn" aria-label="Back" disabled[!input.can_back] onclick=(ipc_call("tab.back", "{}")) { "←" }
                            button type="button" class="kestrel-icon-btn" aria-label="Forward" disabled[!input.can_forward] onclick=(ipc_call("tab.forward", "{}")) { "→" }
                            button type="button" class="kestrel-icon-btn" aria-label="Reload" onclick=(ipc_call("tab.reload", "{}")) { "↻" }
                            button type="button" class="kestrel-icon-btn" aria-label="Home" title="Home (kestrel://start)" onclick=(ipc_call("tab.navigate", "{url:'kestrel://start'}")) { "⌂" }
                        }
                        (render_omnibox_form(&input.active_url, input.is_private_active))
                        button type="button" class=(bookmark_cls) title="Bookmark Page (Ctrl+D)" onclick=(toggle_bm_js) {
                            @if input.active_bookmarked { "Saved" } @else { "Save" }
                        }
                        form class="kestrel-omnibox" style="max-width:128px" onsubmit="event.preventDefault(); const q=this.querySelector('input').value; if(q){window.ipc.postMessage(JSON.stringify({command:'page.find',args:{query:q}}));}" {
                            input id="kestrel-find-input" type="text" placeholder="Find (Ctrl+F)" aria-label="Find in page";
                        }
                        button type="button" class=(vertical_cls) title="Vertical Tabs (Ctrl+B)" onclick=(ipc_call("window.set_tab_layout", "{}")) { "Rail" }
                        button type="button" class=(split_cls) title="Split View" onclick=(ipc_call(if input.split_active { "split.clear" } else { "split.enable" }, "{}")) { "Split" }
                        button type="button" class="kestrel-icon-btn" title="Privacy Shield" onclick=(ipc_call("tab.navigate", "{url:'kestrel://registry'}")) { "Shield " (input.blocked_count) }
                        button type="button" class=(ext_cls) title="Extension Box" onclick=(ipc_call("panel.toggle", "{panel:'extensions'}")) { "Extensions (" (input.extensions_count) ")" }
                        button type="button" class=(ctrl_cls) title="App Control Panel" onclick=(ipc_call("panel.toggle", "{panel:'controls'}")) { "Controls" }
                    }
                    @if input.show_bookmarks_bar {
                        div class="kestrel-bookmarks-bar" {
                            @for bm in &input.bookmarks {
                                button type="button" class="kestrel-bookmark-btn" onclick=(format!("window.ipc.postMessage(JSON.stringify({{command:'tab.navigate',args:{{url:{}}}}}))", serde_json::to_string(&bm.url).unwrap_or_else(|_| "\"\"".to_string()))) {
                                    (bm.title)
                                }
                            }
                            button type="button" class="kestrel-bookmark-btn" onclick=(ipc_call("tab.navigate", "{url:'kestrel://bookmarks'}")) { "Manage Bookmarks" }
                        }
                    }
                }
                script { (PreEscaped(KEYBOARD_SHORTCUTS_JS)) }
            }
        }
    };

    doc.into_string()
}

pub fn render_vertical_rail_html(
    mode: ThemeMode,
    compiled_css: &str,
    tabs: &[ChromeTabView],
    islands: &[TabIslandView],
) -> String {
    let theme_attr = match mode {
        ThemeMode::MicaLight => "light",
        ThemeMode::ObsidianDark => "dark",
    };

    let doc: Markup = html! {
        (DOCTYPE)
        html lang="en" data-theme=(theme_attr) {
            head {
                meta charset="utf-8";
                style { (PreEscaped(compiled_css)) }
            }
            body {
                aside class="kestrel-rail" {
                    button type="button" class="kestrel-card" onclick=(ipc_call("tab.create", "{}")) { "+ New Tab" }
                    button type="button" class="kestrel-card" onclick=(ipc_call("island.create", "{}")) { "+ New Tab Island" }
                    button type="button" class="kestrel-card" onclick=(ipc_call("tab.create_private", "{}")) { "+ Private Tab" }
                    @for island in islands {
                        @let island_tabs: Vec<&ChromeTabView> = tabs.iter().filter(|t| t.island_id == Some(island.id)).collect();
                        @if !island_tabs.is_empty() {
                            button
                                type="button"
                                class="kestrel-island-pill"
                                style=(format!("background:{};justify-content:space-between;", island.color))
                                onclick=(ipc_call("island.toggle_collapse", &format!("{{id:{}}}", island.id)))
                            {
                                span { (island.name) }
                                span { (island_tabs.len()) }
                            }
                            @if !island.collapsed {
                                @for tab in &island_tabs {
                                    (render_tab_chip(tab))
                                }
                            }
                        }
                    }
                    @for tab in tabs.iter().filter(|t| t.island_id.is_none()) {
                        (render_tab_chip(tab))
                    }
                }
                script { (PreEscaped(KEYBOARD_SHORTCUTS_JS)) }
            }
        }
    };

    doc.into_string()
}

pub fn render_side_panel_html(compiled_css: &str, input: &SidePanelRenderInput) -> String {
    let theme_attr = match input.mode {
        ThemeMode::MicaLight => "light",
        ThemeMode::ObsidianDark => "dark",
    };

    let doc: Markup = html! {
        (DOCTYPE)
        html lang="en" data-theme=(theme_attr) {
            head {
                meta charset="utf-8";
                style { (PreEscaped(compiled_css)) }
            }
            body {
                aside class="kestrel-side-panel" {
                    div class="kestrel-panel-header" {
                        div class="kestrel-brand-wrap" {
                            (render_brand_icon(22))
                            h2 class="kestrel-panel-title" {
                                @if input.panel == "extensions" { "Extension Box" } @else { "App Control Panel" }
                            }
                        }
                        button type="button" class="kestrel-icon-btn" onclick=(ipc_call("panel.close", "{}")) { "×" }
                    }

                    @if input.panel == "extensions" {
                        p { "Bundled Chromium/CEF extensions — CRX3 packages unpack immediately and load via --load-extension on browser start:" }
                        @if input.active_url.contains("chromewebstore.google.com/detail/") {
                            button
                                type="button"
                                class="kestrel-control-btn is-active"
                                onclick=(format!("window.ipc.postMessage(JSON.stringify({{command:'extension.install_crx',args:{{source:{}}}}}))", serde_json::to_string(&input.active_url).unwrap_or_else(|_| "\"\"".to_string())))
                            {
                                span { "Install Active Store Extension" }
                                span { "CRX" }
                            }
                        }
                        button type="button" class="kestrel-control-btn" onclick=(ipc_call("tab.navigate", "{url:'https://chromewebstore.google.com'}")) {
                            span { "Open Chrome Web Store" }
                            span { "Store ↗" }
                        }
                        form class="kestrel-omnibox" onsubmit="event.preventDefault(); const n=this.querySelector('input').value.trim(); if(n){window.ipc.postMessage(JSON.stringify({command:'extension.install_crx',args:{source:n}})); this.reset();}" {
                            input type="text" placeholder="Paste Chrome Store URL or 32-char ID..." aria-label="Install Chrome Web Store extension";
                        }
                        form class="kestrel-omnibox" onsubmit="event.preventDefault(); const p=this.querySelector('input').value.trim(); if(p){window.ipc.postMessage(JSON.stringify({command:'extension.install_unpacked',args:{path:p}})); this.reset();}" {
                            input type="text" placeholder="Unpacked extension folder (manifest.json)..." aria-label="Load unpacked extension folder";
                        }
                        div class="kestrel-list" style="margin-top:4px" {
                            @for ext in &input.extensions {
                                div class="kestrel-row" {
                                    div {
                                        strong { (ext.name) }
                                        br;
                                        span { (ext.description) }
                                    }
                                    button
                                        type="button"
                                        class=(if ext.enabled { "kestrel-icon-btn is-active" } else { "kestrel-icon-btn" })
                                        onclick=(format!("window.ipc.postMessage(JSON.stringify({{command:'extension.toggle',args:{{id:{}}}}}))", serde_json::to_string(&ext.id).unwrap_or_else(|_| "\"\"".to_string())))
                                    {
                                        @if ext.enabled { "On" } @else { "Off" }
                                    }
                                }
                            }
                        }
                        button type="button" class="kestrel-control-btn" onclick=(ipc_call("tab.navigate", "{url:'kestrel://extensions'}")) {
                            span { "Open Full Extension Manager" }
                            span { "→" }
                        }
                        button type="button" class="kestrel-control-btn" onclick=(ipc_call("tab.navigate", "{url:'kestrel://registry'}")) {
                            span { "Core Module Registry (" (input.manifests.len()) ")" }
                            span { "→" }
                        }
                    } @else {
                        div class="kestrel-control-grid" {
                            button type="button" class="kestrel-control-btn" onclick=(ipc_call("window.set_theme", "{}")) {
                                span { "Theme" }
                                span { @if input.mode == ThemeMode::MicaLight { "Mica Light" } @else { "Obsidian" } }
                            }
                            button type="button" class=(if input.vertical_tabs { "kestrel-control-btn is-active" } else { "kestrel-control-btn" }) onclick=(ipc_call("window.set_tab_layout", "{}")) {
                                span { "Tab Layout" }
                                span { @if input.vertical_tabs { "Vertical" } @else { "Horizontal" } }
                            }
                            button type="button" class=(if input.split_active { "kestrel-control-btn is-active" } else { "kestrel-control-btn" }) onclick=(ipc_call(if input.split_active { "split.clear" } else { "split.enable" }, "{}")) {
                                span { "Split View" }
                                span { @if input.split_active { "Active" } @else { "Off" } }
                            }
                            button type="button" class=(if input.show_bookmarks_bar { "kestrel-control-btn is-active" } else { "kestrel-control-btn" }) onclick=(ipc_call("settings.toggle_bookmarks_bar", "{}")) {
                                span { "Bookmarks Bar" }
                                span { @if input.show_bookmarks_bar { "Shown" } @else { "Hidden" } }
                            }
                            button type="button" class="kestrel-control-btn" onclick=(ipc_call("tab.create", "{}")) {
                                span { "New Tab" }
                                span { "Ctrl+T" }
                            }
                            button type="button" class="kestrel-control-btn" onclick=(ipc_call("tab.create_private", "{}")) {
                                span { "Private Tab" }
                                span { "Ctrl+Shift+N" }
                            }
                            button type="button" class="kestrel-control-btn" onclick=(ipc_call("island.create", "{}")) {
                                span { "New Tab Island" }
                                span { "Group" }
                            }
                            button type="button" class="kestrel-control-btn" onclick=(ipc_call("tab.reopen_closed", "{}")) {
                                span { "Reopen Tab" }
                                span { "Ctrl+Shift+T" }
                            }
                        }

                        div class="kestrel-row" {
                            span { "Page Zoom: " (input.zoom_percent) "%" }
                            div {
                                button type="button" class="kestrel-icon-btn" onclick=(ipc_call("tab.zoom_out", "{}")) { "-" }
                                button type="button" class="kestrel-icon-btn" onclick=(ipc_call("tab.zoom_reset", "{}")) { "100%" }
                                button type="button" class="kestrel-icon-btn" onclick=(ipc_call("tab.zoom_in", "{}")) { "+" }
                            }
                        }

                        div class="kestrel-list" style="margin-top:2px" {
                            button type="button" class="kestrel-control-btn" onclick=(ipc_call("tab.navigate", "{url:'kestrel://history'}")) {
                                span { "History" }
                                span { "Ctrl+H" }
                            }
                            button type="button" class="kestrel-control-btn" onclick=(ipc_call("tab.navigate", "{url:'kestrel://downloads'}")) {
                                span { "Downloads" }
                                span { "Ctrl+J" }
                            }
                            button type="button" class="kestrel-control-btn" onclick=(ipc_call("tab.navigate", "{url:'kestrel://bookmarks'}")) {
                                span { "Bookmarks Manager" }
                                span { "Open" }
                            }
                            button type="button" class="kestrel-control-btn" onclick=(ipc_call("tab.navigate", "{url:'kestrel://settings'}")) {
                                span { "Browser Settings (" (input.search_engine) ")" }
                                span { "Open" }
                            }
                            button type="button" class="kestrel-control-btn" onclick=(ipc_call("window.devtools", "{}")) {
                                span { "Developer Tools" }
                                span { "F12" }
                            }
                            button type="button" class="kestrel-control-btn" onclick=(ipc_call("window.close", "{}")) {
                                span { "Exit Kestrel Browser" }
                                span { "Close" }
                            }
                        }
                    }
                }
                script { (PreEscaped(KEYBOARD_SHORTCUTS_JS)) }
            }
        }
    };

    doc.into_string()
}

pub fn render_internal_page_html(compiled_css: &str, data: &InternalPageData) -> String {
    let theme_attr = match data.mode {
        ThemeMode::MicaLight => "light",
        ThemeMode::ObsidianDark => "dark",
    };

    let doc: Markup = html! {
        (DOCTYPE)
        html lang="en" data-theme=(theme_attr) {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1.0";
                title { "Kestrel Browser " (APP_VERSION) }
                link rel="icon" type="image/png" href=(app_icon_data_uri());
                style { (PreEscaped(compiled_css)) }
            }
            body {
                main class="kestrel-page" {
                    div class="kestrel-brand-wrap" {
                        (render_brand_icon(28))
                        p { "Kestrel Browser · " (APP_VERSION) " · Bundled Chromium/CEF" }
                    }
                    @if data.url == "kestrel://registry" {
                        h1 { "Module Registry" }
                        p { "Active Rust modules loaded into core-registry (toggle enabled/disabled below):" }
                        div class="kestrel-grid" {
                            @for (manifest, enabled) in &data.manifests {
                                div class="kestrel-card" {
                                    strong { (manifest.name) }
                                    span { (manifest.id) }
                                    button
                                        type="button"
                                        class=(if *enabled { "kestrel-icon-btn is-active" } else { "kestrel-icon-btn" })
                                        onclick=(format!("window.ipc.postMessage(JSON.stringify({{command:'module.toggle',args:{{id:{},enabled:{}}}}}))", serde_json::to_string(&manifest.id).unwrap_or_else(|_| "\"\"".to_string()), !*enabled))
                                    {
                                        @if *enabled { "Active" } @else { "Disabled" }
                                    }
                                }
                            }
                        }
                    } @else if data.url == "kestrel://extensions" {
                        h1 { "Extension Box (Chrome Web Store CRX & Unpacked)" }
                        p { "Paste any Chrome Web Store URL/ID to download and unpack CRX3 into bundled Chromium/CEF, or load a local manifest.json directory:" }
                        div class="kestrel-list" {
                            button type="button" class="kestrel-control-btn" onclick=(ipc_call("tab.navigate", "{url:'https://chromewebstore.google.com'}")) {
                                span { "Browse Chrome Web Store" }
                                span { "Open ↗" }
                            }
                            form class="kestrel-omnibox" onsubmit="event.preventDefault(); const n=this.querySelector('input').value.trim(); if(n){window.ipc.postMessage(JSON.stringify({command:'extension.install_crx',args:{source:n}})); this.reset();}" {
                                input type="text" placeholder="Chrome Web Store URL or 32-char Extension ID (press Enter)..." aria-label="Chrome Web Store CRX";
                            }
                            form class="kestrel-omnibox" onsubmit="event.preventDefault(); const p=this.querySelector('input').value.trim(); if(p){window.ipc.postMessage(JSON.stringify({command:'extension.install_unpacked',args:{path:p}})); this.reset();}" {
                                input type="text" placeholder="Local unpacked extension directory containing manifest.json..." aria-label="Unpacked directory";
                            }
                            @for ext in &data.extensions {
                                div class="kestrel-row" {
                                    div {
                                        strong { (ext.name) " (" (ext.version) ")" }
                                        br;
                                        span { (ext.description) }
                                        @if let Some(ref ext_path) = ext.path {
                                            br;
                                            span { "Path: " (ext_path) }
                                        }
                                    }
                                    div {
                                        button
                                            type="button"
                                            class=(if ext.enabled { "kestrel-icon-btn is-active" } else { "kestrel-icon-btn" })
                                            onclick=(format!("window.ipc.postMessage(JSON.stringify({{command:'extension.toggle',args:{{id:{}}}}}))", serde_json::to_string(&ext.id).unwrap_or_else(|_| "\"\"".to_string())))
                                        {
                                            @if ext.enabled { "Enabled" } @else { "Disabled" }
                                        }
                                        button
                                            type="button"
                                            class="kestrel-icon-btn"
                                            onclick=(format!("window.ipc.postMessage(JSON.stringify({{command:'extension.remove',args:{{id:{}}}}}))", serde_json::to_string(&ext.id).unwrap_or_else(|_| "\"\"".to_string())))
                                        { "Remove" }
                                    }
                                }
                            }
                        }
                    } @else if data.url == "kestrel://bookmarks" {
                        h1 { "Bookmarks" }
                        div class="kestrel-list" {
                            @for bm in &data.bookmarks {
                                div class="kestrel-row" {
                                    div {
                                        strong { (bm.title) }
                                        " — "
                                        span { (bm.url) }
                                    }
                                    div {
                                        button type="button" class="kestrel-icon-btn" onclick=(format!("window.ipc.postMessage(JSON.stringify({{command:'tab.navigate',args:{{url:{}}}}}))", serde_json::to_string(&bm.url).unwrap_or_else(|_| "\"\"".to_string()))) { "Open" }
                                        button type="button" class="kestrel-icon-btn" onclick=(format!("window.ipc.postMessage(JSON.stringify({{command:'bookmark.remove',args:{{url:{}}}}}))", serde_json::to_string(&bm.url).unwrap_or_else(|_| "\"\"".to_string()))) { "Remove" }
                                    }
                                }
                            }
                        }
                    } @else if data.url == "kestrel://history" {
                        h1 { "Browsing History" }
                        button type="button" class="kestrel-icon-btn" onclick=(ipc_call("history.clear", "{}")) { "Clear History" }
                        div class="kestrel-list" {
                            @if data.history.is_empty() {
                                p { "No browsing history recorded yet. Private tabs are never saved." }
                            }
                            @for entry in &data.history {
                                div class="kestrel-row" {
                                    div {
                                        strong { (entry.title) }
                                        " — "
                                        span { (entry.url) }
                                    }
                                    button type="button" class="kestrel-icon-btn" onclick=(format!("window.ipc.postMessage(JSON.stringify({{command:'tab.navigate',args:{{url:{}}}}}))", serde_json::to_string(&entry.url).unwrap_or_else(|_| "\"\"".to_string()))) { "Visit" }
                                }
                            }
                        }
                    } @else if data.url == "kestrel://downloads" {
                        h1 { "Downloads" }
                        button type="button" class="kestrel-icon-btn" onclick=(ipc_call("download.clear", "{}")) { "Clear List" }
                        div class="kestrel-list" {
                            @if data.downloads.is_empty() {
                                p { "No downloads yet. Files download automatically into your Windows Downloads folder." }
                            }
                            @for dl in &data.downloads {
                                div class="kestrel-row" {
                                    div {
                                        strong { (dl.path) }
                                        " — "
                                        span { (dl.url) }
                                    }
                                    span { (dl.status) }
                                }
                            }
                        }
                    } @else if data.url == "kestrel://settings" {
                        h1 { "Browser Settings" }
                        div class="kestrel-list" {
                            div class="kestrel-row" {
                                div {
                                    strong { "Default Search Engine" }
                                    " — Current: " (data.search_engine)
                                }
                                div {
                                    button type="button" class="kestrel-icon-btn" onclick=(ipc_call("settings.update", "{search_engine:'duckduckgo'}")) { "DuckDuckGo" }
                                    button type="button" class="kestrel-icon-btn" onclick=(ipc_call("settings.update", "{search_engine:'startpage'}")) { "Startpage" }
                                    button type="button" class="kestrel-icon-btn" onclick=(ipc_call("settings.update", "{search_engine:'wikipedia'}")) { "Wikipedia" }
                                    button type="button" class="kestrel-icon-btn" onclick=(ipc_call("settings.update", "{search_engine:'github'}")) { "GitHub" }
                                }
                            }
                            div class="kestrel-row" {
                                div {
                                    strong { "Bookmarks Bar" }
                                    " — " @if data.show_bookmarks_bar { "Visible" } @else { "Hidden" }
                                }
                                button type="button" class="kestrel-icon-btn" onclick=(ipc_call("settings.toggle_bookmarks_bar", "{}")) { "Toggle" }
                            }
                            div class="kestrel-row" {
                                div {
                                    strong { "Tracker & Script Shield" }
                                    " — " @if data.block_trackers { "Enabled" } @else { "Disabled" }
                                }
                                button type="button" class="kestrel-icon-btn" onclick=(ipc_call("settings.update", &format!("{{block_trackers:{}}}", !data.block_trackers))) { "Toggle" }
                            }
                        }
                    } @else {
                        h1 { "Kestrel Start" }
                        p { "Enter any web address in the URL Box above or open a workspace shortcut below." }
                        div class="kestrel-grid" {
                            button type="button" class="kestrel-card" onclick=(ipc_call("tab.navigate", "{url:'https://www.rust-lang.org'}")) {
                                strong { "Rust Programming Language" }
                                span { "https://www.rust-lang.org" }
                            }
                            button type="button" class="kestrel-card" onclick=(ipc_call("tab.navigate", "{url:'kestrel://extensions'}")) {
                                strong { "Extension Box" }
                                span { "kestrel://extensions" }
                            }
                            button type="button" class="kestrel-card" onclick=(ipc_call("tab.navigate", "{url:'kestrel://bookmarks'}")) {
                                strong { "Bookmarks" }
                                span { "kestrel://bookmarks" }
                            }
                            button type="button" class="kestrel-card" onclick=(ipc_call("tab.navigate", "{url:'kestrel://history'}")) {
                                strong { "History" }
                                span { "kestrel://history" }
                            }
                            button type="button" class="kestrel-card" onclick=(ipc_call("tab.navigate", "{url:'kestrel://downloads'}")) {
                                strong { "Downloads" }
                                span { "kestrel://downloads" }
                            }
                            button type="button" class="kestrel-card" onclick=(ipc_call("tab.navigate", "{url:'kestrel://settings'}")) {
                                strong { "Settings" }
                                span { "kestrel://settings" }
                            }
                            button type="button" class="kestrel-card" onclick=(ipc_call("tab.navigate", "{url:'kestrel://registry'}")) {
                                strong { "Module Registry" }
                                span { "kestrel://registry" }
                            }
                        }
                    }
                }
                script { (PreEscaped(KEYBOARD_SHORTCUTS_JS)) }
            }
        }
    };

    doc.into_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_wcag_aa_contrast_with_palette() {
        assert!(UiTokens::for_mode(ThemeMode::MicaLight)
            .verify_wcag_aa_contrast()
            .unwrap());
        assert!(UiTokens::for_mode(ThemeMode::ObsidianDark)
            .verify_wcag_aa_contrast()
            .unwrap());
    }

    #[test]
    fn compiles_global_css_with_lightningcss() {
        let css = ":root { --kestrel-accent: #0067c0; } .shell { color: var(--kestrel-accent); }";
        let compiled = compile_global_stylesheet(css).unwrap();
        assert!(compiled.contains("--kestrel-accent:#0067c0"));
    }

    #[test]
    fn renders_tab_islands_extension_box_and_control_panel() {
        let input = ChromeRenderInput {
            mode: ThemeMode::MicaLight,
            tabs: vec![ChromeTabView {
                id: 1,
                title: "Kestrel Start".to_string(),
                url: "kestrel://start".to_string(),
                pinned: true,
                is_private: false,
                active: true,
                split: false,
                island_id: Some(1),
            }],
            islands: vec![TabIslandView {
                id: 1,
                name: "Workspace".to_string(),
                color: "#0067C0".to_string(),
                collapsed: false,
            }],
            active_url: "kestrel://start".to_string(),
            active_title: "Kestrel Start".to_string(),
            active_bookmarked: false,
            is_private_active: false,
            can_back: false,
            can_forward: false,
            zoom_percent: 100,
            vertical_tabs: false,
            split_active: false,
            show_bookmarks_bar: true,
            bookmarks: vec![BookmarkView {
                title: "Rust".to_string(),
                url: "https://www.rust-lang.org/".to_string(),
            }],
            blocked_count: 0,
            active_panel: Some("controls".to_string()),
            extensions_count: 4,
        };
        let chrome = render_chrome_bar_html("", &input);
        assert!(chrome.contains("Workspace"));
        assert!(chrome.contains("Controls"));
        assert!(chrome.contains("Extensions (4)"));

        let panel = render_side_panel_html(
            "",
            &SidePanelRenderInput {
                mode: ThemeMode::MicaLight,
                panel: "controls".to_string(),
                active_url: "kestrel://start".to_string(),
                zoom_percent: 100,
                vertical_tabs: false,
                split_active: false,
                show_bookmarks_bar: true,
                block_trackers: true,
                blocked_count: 0,
                search_engine: "duckduckgo".to_string(),
                extensions: vec![],
                manifests: vec![],
            },
        );
        assert!(panel.contains("App Control Panel"));

        let page = render_internal_page_html(
            "",
            &InternalPageData {
                mode: ThemeMode::MicaLight,
                url: "kestrel://extensions".to_string(),
                manifests: vec![],
                extensions: vec![ExtensionView {
                    id: "ext.test".to_string(),
                    name: "Test Ext".to_string(),
                    version: "1.0.0".to_string(),
                    description: "Desc".to_string(),
                    enabled: true,
                    path: None,
                }],
                bookmarks: vec![],
                history: vec![],
                downloads: vec![],
                search_engine: "duckduckgo".to_string(),
                show_bookmarks_bar: true,
                block_trackers: true,
            },
        );
        assert!(page.contains("Extension Box"));
    }
}
