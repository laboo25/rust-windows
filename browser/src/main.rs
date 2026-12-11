use cef::{ImplBrowser, ImplBrowserHost, ImplFrame};
use chromium_engine::{BrowserTab, ChromiumEngineModule, TabIsland};
use core_registry::ModuleRegistry;
use modules_builtin::{
    kestrel_data_dir, register_all_builtin_modules, BookmarkItem, BrowserExtension,
    BrowserSettings, DownloadItem, HistoryEntry,
};
use parking_lot::RwLock;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Icon, Window, WindowBuilder},
};
use ui_tokens::{
    compile_global_stylesheet, render_chrome_bar_html, render_internal_page_html,
    render_side_panel_html, render_vertical_rail_html, BookmarkView, ChromeRenderInput,
    ChromeTabView, DownloadView, ExtensionView, HistoryView, InternalPageData,
    SidePanelRenderInput, TabIslandView, ThemeMode, KEYBOARD_SHORTCUTS_JS,
};
use window_chrome::{layout::LayoutRect, BrowserLayoutRects, WindowChromeModule};

const GLOBAL_CSS: &str = include_str!("../ui/styles/global.css");
const APP_ICON_RGBA: &[u8] = include_bytes!("../assets/kestrel-64.rgba");

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct IpcEnvelope {
    command: String,
    #[serde(default)]
    args: Value,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum BrowserSlot {
    Chrome,
    Rail,
    SidePanel,
    Tab(u64),
}

pub(crate) enum BrowserEvent {
    Ipc(IpcEnvelope),
    BrowserReady {
        slot: BrowserSlot,
        browser: cef::Browser,
    },
    AddressChanged {
        tab_id: u64,
        url: String,
    },
}

mod cef_handlers {
    use super::{BrowserEvent, BrowserSlot, IpcEnvelope, KEYBOARD_SHORTCUTS_JS};
    use cef::*;
    use serde_json::json;
    use tao::event_loop::EventLoopProxy;

    wrap_browser_process_handler! {
        pub struct KestrelBrowserProcessHandler;

        impl BrowserProcessHandler {}
    }

    wrap_app! {
        pub struct KestrelCefApp {
            extension_dirs: String,
        }

        impl App {
            fn browser_process_handler(&self) -> Option<BrowserProcessHandler> {
                Some(KestrelBrowserProcessHandler::new())
            }

            fn on_before_command_line_processing(
                &self,
                _process_type: Option<&CefString>,
                command_line: Option<&mut CommandLine>,
            ) {
                if self.extension_dirs.is_empty() {
                    return;
                }
                if let Some(cmd) = command_line {
                    cmd.append_switch_with_value(
                        Some(&CefString::from("load-extension")),
                        Some(&CefString::from(self.extension_dirs.as_str())),
                    );
                }
            }
        }
    }

    wrap_life_span_handler! {
        pub struct KestrelLifeSpanHandler {
            slot: BrowserSlot,
            is_private: bool,
            island_id: Option<u64>,
            proxy: EventLoopProxy<BrowserEvent>,
        }

        impl LifeSpanHandler {
            fn on_after_created(&self, browser: Option<&mut Browser>) {
                let Some(b) = browser else {
                    return;
                };
                let _ = self.proxy.send_event(BrowserEvent::BrowserReady {
                    slot: self.slot.clone(),
                    browser: b.clone(),
                });
            }

            fn on_before_popup(
                &self,
                _browser: Option<&mut Browser>,
                _frame: Option<&mut Frame>,
                _popup_id: ::std::os::raw::c_int,
                target_url: Option<&CefString>,
                _target_frame_name: Option<&CefString>,
                _target_disposition: WindowOpenDisposition,
                _user_gesture: ::std::os::raw::c_int,
                _popup_features: Option<&PopupFeatures>,
                _window_info: Option<&mut WindowInfo>,
                _client: Option<&mut Option<Client>>,
                _settings: Option<&mut BrowserSettings>,
                _extra_info: Option<&mut Option<DictionaryValue>>,
                _no_javascript_access: Option<&mut ::std::os::raw::c_int>,
            ) -> ::std::os::raw::c_int {
                if let Some(url) = target_url {
                    let target = url.to_string();
                    if !target.is_empty() {
                        let _ = self.proxy.send_event(BrowserEvent::Ipc(IpcEnvelope {
                            command: "tab.create".to_string(),
                            args: json!({
                                "url": target,
                                "private": self.is_private,
                                "island_id": self.island_id
                            }),
                        }));
                    }
                }
                1
            }
        }
    }

    wrap_display_handler! {
        pub struct KestrelDisplayHandler {
            slot: BrowserSlot,
            proxy: EventLoopProxy<BrowserEvent>,
        }

        impl DisplayHandler {
            fn on_title_change(&self, _browser: Option<&mut Browser>, title: Option<&CefString>) {
                let BrowserSlot::Tab(tab_id) = self.slot else {
                    return;
                };
                let Some(t) = title else {
                    return;
                };
                let _ = self.proxy.send_event(BrowserEvent::Ipc(IpcEnvelope {
                    command: "tab.set_title".to_string(),
                    args: json!({ "id": tab_id, "title": t.to_string() }),
                }));
            }

            fn on_address_change(
                &self,
                _browser: Option<&mut Browser>,
                _frame: Option<&mut Frame>,
                url: Option<&CefString>,
            ) {
                let BrowserSlot::Tab(tab_id) = self.slot else {
                    return;
                };
                let Some(u) = url else {
                    return;
                };
                let _ = self.proxy.send_event(BrowserEvent::AddressChanged {
                    tab_id,
                    url: u.to_string(),
                });
            }
        }
    }

    wrap_load_handler! {
        pub struct KestrelLoadHandler {
            ipc_port: u16,
            is_tab: bool,
        }

        impl LoadHandler {
            fn on_load_end(
                &self,
                _browser: Option<&mut Browser>,
                frame: Option<&mut Frame>,
                _http_status_code: ::std::os::raw::c_int,
            ) {
                if !self.is_tab {
                    return;
                }
                let Some(f) = frame else {
                    return;
                };
                let js = format!(
                    "window.__KESTREL_IPC_PORT={};{}",
                    self.ipc_port, KEYBOARD_SHORTCUTS_JS
                );
                let cef_js = CefString::from(js.as_str());
                let empty = CefString::from("");
                f.execute_java_script(Some(&cef_js), Some(&empty), 0);
            }
        }
    }

    wrap_client! {
        pub struct KestrelClient {
            life_span: LifeSpanHandler,
            display: DisplayHandler,
            load: LoadHandler,
        }

        impl Client {
            fn life_span_handler(&self) -> Option<LifeSpanHandler> {
                Some(self.life_span.clone())
            }

            fn display_handler(&self) -> Option<DisplayHandler> {
                Some(self.display.clone())
            }

            fn load_handler(&self) -> Option<LoadHandler> {
                Some(self.load.clone())
            }
        }
    }
}

use cef_handlers::{
    KestrelCefApp, KestrelClient, KestrelDisplayHandler, KestrelLifeSpanHandler,
    KestrelLoadHandler,
};

#[derive(Default)]
struct UiHtmlStore {
    chrome_html: String,
    rail_html: String,
    panel_html: String,
    internal_html: HashMap<String, String>,
}

struct Snapshot {
    theme: ThemeMode,
    vertical_tabs: bool,
    tabs: Vec<BrowserTab>,
    islands: Vec<TabIsland>,
    active_id: u64,
    blocked: u64,
    settings: BrowserSettings,
    bookmarks: Vec<BookmarkItem>,
    history: Vec<HistoryEntry>,
    downloads: Vec<DownloadItem>,
    extensions: Vec<BrowserExtension>,
}

struct BrowserRuntime {
    window: Window,
    registry: Arc<ModuleRegistry>,
    proxy: EventLoopProxy<BrowserEvent>,
    ipc_port: u16,
    ui_store: Arc<RwLock<UiHtmlStore>>,
    compiled_css: String,
    chrome_browser: Option<cef::Browser>,
    rail_browser: Option<cef::Browser>,
    side_panel_browser: Option<cef::Browser>,
    tab_browsers: HashMap<u64, cef::Browser>,
    split_pair: Option<(u64, u64)>,
    active_panel: Option<String>,
}

fn read_snapshot(registry: &ModuleRegistry) -> Snapshot {
    let win_state = registry
        .dispatch("window.state", json!({}))
        .map(|r| r.payload)
        .unwrap_or_else(|_| json!({}));

    let theme = match win_state["state"]["theme"].as_str() {
        Some("ObsidianDark") => ThemeMode::ObsidianDark,
        _ => ThemeMode::MicaLight,
    };
    let vertical_tabs = win_state["state"]["tab_layout"].as_str() == Some("vertical");

    let tab_res = registry
        .dispatch("tab.list", json!({}))
        .map(|r| r.payload)
        .unwrap_or_else(|_| json!({}));
    let tabs: Vec<BrowserTab> = serde_json::from_value(tab_res["tabs"].clone()).unwrap_or_default();
    let islands: Vec<TabIsland> =
        serde_json::from_value(tab_res["islands"].clone()).unwrap_or_default();
    let active_id = tab_res["active_tab_id"].as_u64().unwrap_or(1);

    let blocked = registry
        .dispatch("shield.stats", json!({}))
        .ok()
        .and_then(|r| r.payload["blocked"].as_u64())
        .unwrap_or(0);

    let settings: BrowserSettings = registry
        .dispatch("settings.get", json!({}))
        .ok()
        .and_then(|r| serde_json::from_value(r.payload["settings"].clone()).ok())
        .unwrap_or_default();

    let bookmarks: Vec<BookmarkItem> = registry
        .dispatch("bookmark.list", json!({}))
        .ok()
        .and_then(|r| serde_json::from_value(r.payload["bookmarks"].clone()).ok())
        .unwrap_or_default();

    let history: Vec<HistoryEntry> = registry
        .dispatch("history.list", json!({}))
        .ok()
        .and_then(|r| serde_json::from_value(r.payload["entries"].clone()).ok())
        .unwrap_or_default();

    let downloads: Vec<DownloadItem> = registry
        .dispatch("download.list", json!({}))
        .ok()
        .and_then(|r| serde_json::from_value(r.payload["downloads"].clone()).ok())
        .unwrap_or_default();

    let extensions: Vec<BrowserExtension> = registry
        .dispatch("extension.list", json!({}))
        .ok()
        .and_then(|r| serde_json::from_value(r.payload["extensions"].clone()).ok())
        .unwrap_or_default();

    Snapshot {
        theme,
        vertical_tabs,
        tabs,
        islands,
        active_id,
        blocked,
        settings,
        bookmarks,
        history,
        downloads,
        extensions,
    }
}

fn map_extensions(extensions: &[BrowserExtension]) -> Vec<ExtensionView> {
    extensions
        .iter()
        .map(|e| ExtensionView {
            id: e.id.clone(),
            name: e.name.clone(),
            version: e.version.clone(),
            description: e.description.clone(),
            enabled: e.enabled,
            path: e.path.clone(),
        })
        .collect()
}

fn build_internal_page_data(
    snap: &Snapshot,
    registry: &ModuleRegistry,
    url: &str,
) -> InternalPageData {
    InternalPageData {
        mode: snap.theme,
        url: url.to_string(),
        manifests: registry.list_manifests(),
        extensions: map_extensions(&snap.extensions),
        bookmarks: snap
            .bookmarks
            .iter()
            .map(|b| BookmarkView {
                title: b.title.clone(),
                url: b.url.clone(),
            })
            .collect(),
        history: snap
            .history
            .iter()
            .map(|h| HistoryView {
                title: h.title.clone(),
                url: h.url.clone(),
                visited_at: h.visited_at,
            })
            .collect(),
        downloads: snap
            .downloads
            .iter()
            .map(|d| DownloadView {
                url: d.url.clone(),
                path: d.path.clone(),
                status: d.status.clone(),
            })
            .collect(),
        search_engine: snap.settings.search_engine.clone(),
        show_bookmarks_bar: snap.settings.show_bookmarks_bar,
        block_trackers: snap.settings.block_trackers,
    }
}

fn start_loopback_server(
    ui_store: Arc<RwLock<UiHtmlStore>>,
    proxy: EventLoopProxy<BrowserEvent>,
) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback ipc server");
    let port = listener.local_addr().expect("loopback local addr").port();

    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let ui_store = Arc::clone(&ui_store);
            let proxy = proxy.clone();
            std::thread::spawn(move || {
                let mut reader = BufReader::new(stream);
                let mut request_line = String::new();
                if reader.read_line(&mut request_line).is_err() {
                    return;
                }
                let mut content_length = 0usize;
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).is_err() || line == "\r\n" || line.is_empty() {
                        break;
                    }
                    let lower = line.to_ascii_lowercase();
                    if let Some(rest) = lower.strip_prefix("content-length:") {
                        content_length = rest.trim().parse().unwrap_or(0);
                    }
                }

                let mut parts = request_line.split_whitespace();
                let method = parts.next().unwrap_or("GET");
                let target = parts.next().unwrap_or("/");

                let (status, content_type, body) = if method == "OPTIONS" {
                    ("204 No Content", "text/plain; charset=utf-8", String::new())
                } else if method == "POST" && target.starts_with("/ipc") {
                    let mut buf = vec![0u8; content_length.min(1024 * 1024)];
                    if reader.read_exact(&mut buf).is_ok() {
                        if let Ok(msg) = serde_json::from_slice::<IpcEnvelope>(&buf) {
                            let _ = proxy.send_event(BrowserEvent::Ipc(msg));
                        }
                    }
                    ("200 OK", "application/json", "{\"ok\":true}".to_string())
                } else if target.starts_with("/chrome") {
                    (
                        "200 OK",
                        "text/html; charset=utf-8",
                        ui_store.read().chrome_html.clone(),
                    )
                } else if target.starts_with("/rail") {
                    (
                        "200 OK",
                        "text/html; charset=utf-8",
                        ui_store.read().rail_html.clone(),
                    )
                } else if target.starts_with("/panel") {
                    (
                        "200 OK",
                        "text/html; charset=utf-8",
                        ui_store.read().panel_html.clone(),
                    )
                } else if let Some(rest) = target.strip_prefix("/internal?url=") {
                    let key = rest.split('&').next().unwrap_or("kestrel://start");
                    let html = ui_store
                        .read()
                        .internal_html
                        .get(key)
                        .cloned()
                        .unwrap_or_default();
                    ("200 OK", "text/html; charset=utf-8", html)
                } else {
                    ("404 Not Found", "text/plain", "Not Found".to_string())
                };

                let mut stream = reader.into_inner();
                let resp = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(resp.as_bytes());
            });
        }
    });

    port
}

fn collect_enabled_extension_dirs() -> String {
    let ext_file = kestrel_data_dir().join("extensions.json");
    let Ok(raw) = std::fs::read_to_string(ext_file) else {
        return String::new();
    };
    let Ok(list) = serde_json::from_str::<Vec<BrowserExtension>>(&raw) else {
        return String::new();
    };
    list.into_iter()
        .filter(|e| e.enabled)
        .filter_map(|e| e.path)
        .filter(|p| std::path::Path::new(p).join("manifest.json").exists())
        .collect::<Vec<_>>()
        .join(",")
}

fn execute_script_on_browser(browser: &cef::Browser, script: &str) {
    let Some(frame) = browser.main_frame() else {
        return;
    };
    let cef_js = cef::CefString::from(script);
    let empty = cef::CefString::from("");
    frame.execute_java_script(Some(&cef_js), Some(&empty), 0);
}

#[cfg(windows)]
fn apply_native_child_bounds(
    window: &Window,
    browser: &cef::Browser,
    rect: LayoutRect,
    visible: bool,
) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{MoveWindow, ShowWindow, SW_HIDE, SW_SHOWNA};

    let Some(host) = browser.host() else {
        return;
    };
    let scale = window.scale_factor();
    let x = (rect.x as f64 * scale).round() as i32;
    let y = (rect.y as f64 * scale).round() as i32;
    let w = (rect.width as f64 * scale).round().max(1.0) as i32;
    let h = (rect.height as f64 * scale).round().max(1.0) as i32;

    let hwnd = HWND(host.window_handle().0 as _);
    unsafe {
        let _ = MoveWindow(hwnd, x, y, w, h, true);
        let _ = ShowWindow(hwnd, if visible { SW_SHOWNA } else { SW_HIDE });
    }
}

#[cfg(not(windows))]
fn apply_native_child_bounds(
    _window: &Window,
    _browser: &cef::Browser,
    _rect: LayoutRect,
    _visible: bool,
) {
}

impl BrowserRuntime {
    fn browser_url_for(&self, url: &str) -> String {
        if url.starts_with("kestrel://") {
            format!("http://127.0.0.1:{}/internal?url={url}", self.ipc_port)
        } else {
            url.to_string()
        }
    }

    fn spawn_cef_child(
        &self,
        slot: BrowserSlot,
        rect: LayoutRect,
        url: &str,
        is_private: bool,
        island_id: Option<u64>,
    ) {
        let scale = self.window.scale_factor();
        let bounds = cef::Rect {
            x: (rect.x as f64 * scale).round() as i32,
            y: (rect.y as f64 * scale).round() as i32,
            width: (rect.width as f64 * scale).round().max(1.0) as i32,
            height: (rect.height as f64 * scale).round().max(1.0) as i32,
        };

        #[cfg(windows)]
        let window_info = {
            use tao::platform::windows::WindowExtWindows;
            let parent_handle = cef::WindowHandle(self.window.hwnd() as _);
            cef::WindowInfo::default().set_as_child(parent_handle, &bounds)
        };
        #[cfg(not(windows))]
        let window_info = {
            let _ = bounds;
            cef::WindowInfo::default()
        };

        let is_tab = matches!(slot, BrowserSlot::Tab(_));
        let life_span = KestrelLifeSpanHandler::new(
            slot.clone(),
            is_private,
            island_id,
            self.proxy.clone(),
        );
        let display = KestrelDisplayHandler::new(slot, self.proxy.clone());
        let load = KestrelLoadHandler::new(self.ipc_port, is_tab);
        let mut client = KestrelClient::new(life_span, display, load);

        let cef_url = cef::CefString::from(url);
        let browser_settings = cef::BrowserSettings::default();
        cef::browser_host_create_browser(
            Some(&window_info),
            Some(&mut client),
            Some(&cef_url),
            Some(&browser_settings),
            None,
            None,
        );
    }

    fn current_rects(&self, snap: &Snapshot) -> BrowserLayoutRects {
        let logical = self
            .window
            .inner_size()
            .to_logical::<f64>(self.window.scale_factor());
        BrowserLayoutRects::compute(
            logical.width.round() as u32,
            logical.height.round() as u32,
            snap.vertical_tabs,
            false,
            self.split_pair.is_some(),
            snap.settings.show_bookmarks_bar,
            self.active_panel.is_some(),
        )
    }

    fn relayout_views(&self) {
        let snap = read_snapshot(&self.registry);
        self.apply_bounds(&snap);
    }

    fn apply_bounds(&self, snap: &Snapshot) {
        let rects = self.current_rects(snap);

        if let Some(ref b) = self.chrome_browser {
            apply_native_child_bounds(&self.window, b, rects.chrome_bar, true);
        }
        if let Some(ref b) = self.rail_browser {
            if let Some(rail_rect) = rects.vertical_rail {
                apply_native_child_bounds(&self.window, b, rail_rect, true);
            } else {
                apply_native_child_bounds(
                    &self.window,
                    b,
                    LayoutRect {
                        x: 0,
                        y: rects.chrome_bar.height,
                        width: 224,
                        height: 600,
                    },
                    false,
                );
            }
        }
        if let Some(ref b) = self.side_panel_browser {
            if let Some(panel_rect) = rects.side_panel {
                apply_native_child_bounds(&self.window, b, panel_rect, true);
            } else {
                apply_native_child_bounds(
                    &self.window,
                    b,
                    LayoutRect {
                        x: 960,
                        y: rects.chrome_bar.height,
                        width: 320,
                        height: 600,
                    },
                    false,
                );
            }
        }

        let secondary_id = self.split_pair.map(|(_, right)| right);
        for (id, browser) in &self.tab_browsers {
            if *id == snap.active_id {
                apply_native_child_bounds(&self.window, browser, rects.primary_viewport, true);
            } else if Some(*id) == secondary_id {
                if let Some(sec_rect) = rects.secondary_viewport {
                    apply_native_child_bounds(&self.window, browser, sec_rect, true);
                }
            } else {
                apply_native_child_bounds(&self.window, browser, rects.primary_viewport, false);
            }
        }
    }

    fn sync_views(&self) {
        let snap = read_snapshot(&self.registry);
        self.apply_bounds(&snap);
        let secondary_id = self.split_pair.map(|(_, right)| right);

        let tab_views: Vec<ChromeTabView> = snap
            .tabs
            .iter()
            .map(|t| ChromeTabView {
                id: t.id,
                title: t.title.clone(),
                url: t.url.clone(),
                pinned: t.pinned,
                is_private: t.is_private,
                active: t.id == snap.active_id,
                split: Some(t.id) == secondary_id,
                island_id: t.island_id,
            })
            .collect();

        let island_views: Vec<TabIslandView> = snap
            .islands
            .iter()
            .map(|i| TabIslandView {
                id: i.id,
                name: i.name.clone(),
                color: i.color.clone(),
                collapsed: i.collapsed,
            })
            .collect();

        let active_tab = snap.tabs.iter().find(|t| t.id == snap.active_id);
        let active_url = active_tab
            .map(|t| t.url.clone())
            .unwrap_or_else(|| "kestrel://start".to_string());
        let active_title = active_tab
            .map(|t| t.title.clone())
            .unwrap_or_else(|| "Kestrel Start".to_string());
        let is_private_active = active_tab.map(|t| t.is_private).unwrap_or(false);
        let can_back = active_tab.map(|t| t.history_index > 0).unwrap_or(false);
        let can_forward = active_tab
            .map(|t| t.history_index + 1 < t.history.len())
            .unwrap_or(false);
        let zoom_percent = active_tab
            .map(|t| (t.zoom_factor * 100.0).round() as u32)
            .unwrap_or(100);
        let active_bookmarked = snap.bookmarks.iter().any(|b| b.url == active_url);
        let enabled_ext_count = snap.extensions.iter().filter(|e| e.enabled).count();

        let chrome_input = ChromeRenderInput {
            mode: snap.theme,
            tabs: tab_views.clone(),
            islands: island_views.clone(),
            active_url: active_url.clone(),
            active_title,
            active_bookmarked,
            is_private_active,
            can_back,
            can_forward,
            zoom_percent,
            vertical_tabs: snap.vertical_tabs,
            split_active: self.split_pair.is_some(),
            show_bookmarks_bar: snap.settings.show_bookmarks_bar,
            bookmarks: snap
                .bookmarks
                .iter()
                .map(|b| BookmarkView {
                    title: b.title.clone(),
                    url: b.url.clone(),
                })
                .collect(),
            blocked_count: snap.blocked,
            active_panel: self.active_panel.clone(),
            extensions_count: enabled_ext_count,
        };

        let chrome_html = render_chrome_bar_html(&self.compiled_css, &chrome_input);
        let rail_html = if snap.vertical_tabs {
            render_vertical_rail_html(
                snap.theme,
                &self.compiled_css,
                &tab_views,
                &island_views,
            )
        } else {
            String::new()
        };
        let panel_html = if let Some(ref panel) = self.active_panel {
            render_side_panel_html(
                &self.compiled_css,
                &SidePanelRenderInput {
                    mode: snap.theme,
                    panel: panel.clone(),
                    active_url,
                    zoom_percent,
                    vertical_tabs: snap.vertical_tabs,
                    split_active: self.split_pair.is_some(),
                    show_bookmarks_bar: snap.settings.show_bookmarks_bar,
                    block_trackers: snap.settings.block_trackers,
                    blocked_count: snap.blocked,
                    search_engine: snap.settings.search_engine.clone(),
                    extensions: map_extensions(&snap.extensions),
                    manifests: self.registry.list_manifests(),
                },
            )
        } else {
            String::new()
        };

        {
            let mut store = self.ui_store.write();
            store.chrome_html = chrome_html;
            if !rail_html.is_empty() {
                store.rail_html = rail_html;
            }
            if !panel_html.is_empty() {
                store.panel_html = panel_html;
            }
            for url in [
                "kestrel://start",
                "kestrel://extensions",
                "kestrel://bookmarks",
                "kestrel://history",
                "kestrel://downloads",
                "kestrel://settings",
                "kestrel://registry",
            ] {
                let page_data = build_internal_page_data(&snap, &self.registry, url);
                store.internal_html.insert(
                    url.to_string(),
                    render_internal_page_html(&self.compiled_css, &page_data),
                );
            }
        }

        if let Some(ref b) = self.chrome_browser {
            b.reload_ignore_cache();
        }
        if let (true, Some(ref b)) = (snap.vertical_tabs, &self.rail_browser) {
            b.reload_ignore_cache();
        }
        if let (true, Some(ref b)) = (self.active_panel.is_some(), &self.side_panel_browser) {
            b.reload_ignore_cache();
        }

        for target_id in std::iter::once(snap.active_id).chain(secondary_id) {
            let Some(tab) = snap.tabs.iter().find(|t| t.id == target_id) else {
                continue;
            };
            if !tab.url.starts_with("kestrel://") {
                continue;
            }
            if let Some(browser) = self.tab_browsers.get(&target_id) {
                browser.reload_ignore_cache();
            }
        }
    }
}

fn bootstrap_registry() -> Result<Arc<ModuleRegistry>, Box<dyn std::error::Error>> {
    let registry = Arc::new(ModuleRegistry::new());
    registry.register(Arc::new(WindowChromeModule::new()))?;
    registry.register(Arc::new(ChromiumEngineModule::new()))?;
    register_all_builtin_modules(&registry)?;
    Ok(registry)
}

fn focus_chrome_element(browser: &Option<cef::Browser>, element_id: &str) {
    let Some(ref b) = browser else {
        return;
    };
    if let Some(host) = b.host() {
        host.set_focus(1);
    }
    let script = format!(
        "(function(){{var el=document.getElementById('{element_id}');if(el){{el.focus();el.select();}}}})();"
    );
    execute_script_on_browser(b, &script);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = cef::args::Args::new();
    let extension_dirs = collect_enabled_extension_dirs();
    let mut app = KestrelCefApp::new(extension_dirs);
    let exit_code = cef::execute_process(
        Some(args.as_main_args()),
        Some(&mut app),
        std::ptr::null_mut(),
    );
    if exit_code >= 0 {
        std::process::exit(exit_code);
    }

    tracing_subscriber::fmt::init();

    let registry = bootstrap_registry()?;
    let compiled_css = compile_global_stylesheet(GLOBAL_CSS)?;

    let cef_cache_dir = kestrel_data_dir().join("cef_cache");
    let _ = std::fs::create_dir_all(&cef_cache_dir);

    let mut settings = cef::Settings::default();
    settings.no_sandbox = 1;
    settings.multi_threaded_message_loop = 0;
    settings.root_cache_path = cef::CefString::from(cef_cache_dir.to_string_lossy().as_ref());

    if cef::initialize(
        Some(args.as_main_args()),
        Some(&settings),
        Some(&mut app),
        std::ptr::null_mut(),
    ) == 0
    {
        return Err("failed to initialize bundled Chromium/CEF".into());
    }

    let event_loop = EventLoopBuilder::<BrowserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let ui_store = Arc::new(RwLock::new(UiHtmlStore::default()));
    let ipc_port = start_loopback_server(Arc::clone(&ui_store), proxy.clone());

    let window_icon = Icon::from_rgba(APP_ICON_RGBA.to_vec(), 64, 64).ok();
    let mut win_builder = WindowBuilder::new()
        .with_title(format!("Kestrel Browser {}", registry.app_version()))
        .with_decorations(false)
        .with_inner_size(LogicalSize::new(1280.0, 820.0));
    if let Some(icon) = window_icon {
        win_builder = win_builder.with_window_icon(Some(icon));
    }
    let window = win_builder.build(&event_loop)?;

    #[cfg(windows)]
    {
        use tao::platform::windows::WindowExtWindows;
        WindowChromeModule::apply_win32_dwm_backdrop(window.hwnd(), ThemeMode::MicaLight);
    }

    let initial_rects =
        BrowserLayoutRects::compute(1280, 820, false, false, false, true, false);

    let mut runtime = BrowserRuntime {
        window,
        registry,
        proxy,
        ipc_port,
        ui_store,
        compiled_css,
        chrome_browser: None,
        rail_browser: None,
        side_panel_browser: None,
        tab_browsers: HashMap::new(),
        split_pair: None,
        active_panel: None,
    };

    runtime.sync_views();

    runtime.spawn_cef_child(
        BrowserSlot::Chrome,
        initial_rects.chrome_bar,
        &format!("http://127.0.0.1:{ipc_port}/chrome"),
        false,
        None,
    );
    runtime.spawn_cef_child(
        BrowserSlot::Rail,
        LayoutRect {
            x: 0,
            y: initial_rects.chrome_bar.height,
            width: 224,
            height: 700,
        },
        &format!("http://127.0.0.1:{ipc_port}/rail"),
        false,
        None,
    );
    runtime.spawn_cef_child(
        BrowserSlot::SidePanel,
        LayoutRect {
            x: 960,
            y: initial_rects.chrome_bar.height,
            width: 320,
            height: 700,
        },
        &format!("http://127.0.0.1:{ipc_port}/panel"),
        false,
        None,
    );
    runtime.spawn_cef_child(
        BrowserSlot::Tab(1),
        initial_rects.primary_viewport,
        &runtime.browser_url_for("kestrel://start"),
        false,
        Some(1),
    );

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(12));

        match event {
            Event::MainEventsCleared => {
                cef::do_message_loop_work();
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                cef::shutdown();
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } => runtime.relayout_views(),
            Event::UserEvent(BrowserEvent::BrowserReady { slot, browser }) => {
                match slot {
                    BrowserSlot::Chrome => runtime.chrome_browser = Some(browser),
                    BrowserSlot::Rail => runtime.rail_browser = Some(browser),
                    BrowserSlot::SidePanel => runtime.side_panel_browser = Some(browser),
                    BrowserSlot::Tab(id) => {
                        let snap = read_snapshot(&runtime.registry);
                        if snap.tabs.iter().any(|t| t.id == id) {
                            runtime.tab_browsers.insert(id, browser);
                        } else if let Some(host) = browser.host() {
                            host.close_browser(1);
                        }
                    }
                }
                runtime.relayout_views();
            }
            Event::UserEvent(BrowserEvent::AddressChanged { tab_id, url }) => {
                let is_internal = url.starts_with(&format!("http://127.0.0.1:{}/", runtime.ipc_port));
                if (url.starts_with("http://") || url.starts_with("https://")) && !is_internal {
                    let snap = read_snapshot(&runtime.registry);
                    let is_private = snap
                        .tabs
                        .iter()
                        .find(|t| t.id == tab_id)
                        .map(|t| t.is_private)
                        .unwrap_or(false);
                    if !is_private {
                        let _ = runtime.registry.dispatch(
                            "history.record",
                            json!({
                                "url": url,
                                "title": ChromiumEngineModule::derive_title(&url)
                            }),
                        );
                    }
                    let _ = runtime.registry.dispatch(
                        "tab.sync_url",
                        json!({ "id": tab_id, "url": url }),
                    );
                    runtime.sync_views();
                }
            }
            Event::UserEvent(BrowserEvent::Ipc(msg)) => {
                match msg.command.as_str() {
                    "window.drag" => {
                        let _ = runtime.window.drag_window();
                        return;
                    }
                    "window.minimize" => {
                        runtime.window.set_minimized(true);
                        return;
                    }
                    "window.toggle_maximize" => {
                        runtime
                            .window
                            .set_maximized(!runtime.window.is_maximized());
                    }
                    "window.close" => {
                        cef::shutdown();
                        *control_flow = ControlFlow::Exit;
                        return;
                    }
                    "window.devtools" => {
                        let snap = read_snapshot(&runtime.registry);
                        if let Some(host) = runtime
                            .tab_browsers
                            .get(&snap.active_id)
                            .and_then(|b| b.host())
                        {
                            let info = cef::WindowInfo::default();
                            let mut client = KestrelClient::new(
                                KestrelLifeSpanHandler::new(
                                    BrowserSlot::Tab(snap.active_id),
                                    false,
                                    None,
                                    runtime.proxy.clone(),
                                ),
                                KestrelDisplayHandler::new(
                                    BrowserSlot::Tab(snap.active_id),
                                    runtime.proxy.clone(),
                                ),
                                KestrelLoadHandler::new(runtime.ipc_port, false),
                            );
                            let settings = cef::BrowserSettings::default();
                            let point = cef::Point::default();
                            host.show_dev_tools(
                                Some(&info),
                                Some(&mut client),
                                Some(&settings),
                                Some(&point),
                            );
                        }
                        return;
                    }
                    "panel.toggle" => {
                        let requested = msg
                            .args
                            .get("panel")
                            .and_then(|v| v.as_str())
                            .unwrap_or("controls")
                            .to_string();
                        if runtime.active_panel.as_deref() == Some(requested.as_str()) {
                            runtime.active_panel = None;
                        } else {
                            runtime.active_panel = Some(requested);
                        }
                    }
                    "panel.close" => {
                        runtime.active_panel = None;
                    }
                    "module.toggle" => {
                        if let (Some(id), Some(enabled)) = (
                            msg.args.get("id").and_then(|v| v.as_str()),
                            msg.args.get("enabled").and_then(|v| v.as_bool()),
                        ) {
                            let _ = runtime.registry.set_enabled(id, enabled);
                        }
                    }
                    "extension.install_crx" | "extension.install_unpacked" | "extension.toggle" => {
                        let _ = runtime.registry.dispatch(&msg.command, msg.args);
                    }
                    "omnibox.focus" => {
                        focus_chrome_element(&runtime.chrome_browser, "kestrel-omnibox-input");
                        return;
                    }
                    "find.focus" => {
                        focus_chrome_element(&runtime.chrome_browser, "kestrel-find-input");
                        return;
                    }
                    "bookmark.toggle_active" => {
                        let snap = read_snapshot(&runtime.registry);
                        if let Some(tab) = snap.tabs.iter().find(|t| t.id == snap.active_id) {
                            let _ = runtime.registry.dispatch(
                                "bookmark.toggle",
                                json!({ "url": tab.url, "title": tab.title }),
                            );
                        }
                    }
                    "tab.set_title" => {
                        let Ok(res) = runtime.registry.dispatch("tab.set_title", msg.args) else {
                            return;
                        };
                        if res.payload["updated"].as_bool() != Some(true) {
                            return;
                        }
                        let (Some(id), Some(title)) = (
                            res.payload["tab"]["id"].as_u64(),
                            res.payload["tab"]["title"].as_str(),
                        ) else {
                            return;
                        };
                        if let Ok(escaped) = serde_json::to_string(title) {
                            let script = format!(
                                "document.querySelectorAll('[data-tab-title=\"{id}\"]').forEach(function(n){{n.textContent={escaped};}});"
                            );
                            if let Some(ref b) = runtime.chrome_browser {
                                execute_script_on_browser(b, &script);
                            }
                            if let Some(ref b) = runtime.rail_browser {
                                execute_script_on_browser(b, &script);
                            }
                        }
                        return;
                    }
                    "page.find" => {
                        let snap = read_snapshot(&runtime.registry);
                        if let (Some(q), Some(host)) = (
                            msg.args.get("query").and_then(|v| v.as_str()),
                            runtime
                                .tab_browsers
                                .get(&snap.active_id)
                                .and_then(|b| b.host()),
                        ) {
                            let q_str = cef::CefString::from(q);
                            host.find(Some(&q_str), 1, 0, 1);
                        }
                        return;
                    }
                    "window.set_theme" => {
                        if let Ok(res) = runtime.registry.dispatch("window.set_theme", msg.args) {
                            let mode = match res.payload["state"]["theme"].as_str() {
                                Some("ObsidianDark") => ThemeMode::ObsidianDark,
                                _ => ThemeMode::MicaLight,
                            };
                            #[cfg(windows)]
                            {
                                use tao::platform::windows::WindowExtWindows;
                                WindowChromeModule::apply_win32_dwm_backdrop(
                                    runtime.window.hwnd(),
                                    mode,
                                );
                            }
                            let _ = mode;
                        }
                    }
                    "tab.create" | "tab.create_private" | "tab.duplicate" | "tab.reopen_closed" => {
                        if let Ok(res) = runtime.registry.dispatch(&msg.command, msg.args) {
                            if let Some(id) = res.payload["tab"]["id"].as_u64() {
                                let raw_url = res.payload["tab"]["url"]
                                    .as_str()
                                    .unwrap_or("kestrel://start");
                                let is_priv = res.payload["tab"]["is_private"]
                                    .as_bool()
                                    .unwrap_or(false);
                                let island_id = res.payload["tab"]["island_id"].as_u64();
                                let snap = read_snapshot(&runtime.registry);
                                let rects = runtime.current_rects(&snap);
                                let resolved = runtime.browser_url_for(raw_url);
                                runtime.spawn_cef_child(
                                    BrowserSlot::Tab(id),
                                    rects.primary_viewport,
                                    &resolved,
                                    is_priv,
                                    island_id,
                                );
                            }
                        }
                    }
                    "tab.close" => {
                        if let Ok(res) = runtime.registry.dispatch("tab.close", msg.args) {
                            if res.payload["closed"].as_bool() == Some(true) {
                                if let Some(closed_id) = res.payload["id"].as_u64() {
                                    if let Some(host) = runtime
                                        .tab_browsers
                                        .remove(&closed_id)
                                        .and_then(|b| b.host())
                                    {
                                        host.close_browser(1);
                                    }
                                    if matches!(
                                        runtime.split_pair,
                                        Some((l, r)) if l == closed_id || r == closed_id
                                    ) {
                                        runtime.split_pair = None;
                                    }
                                }
                            }
                        }
                    }
                    "tab.activate" | "tab.next" | "tab.prev" => {
                        if let Ok(res) = runtime.registry.dispatch(&msg.command, msg.args) {
                            if let Some(id) = res.payload["active_tab_id"].as_u64() {
                                if let Some(host) = runtime
                                    .tab_browsers
                                    .get(&id)
                                    .and_then(|b| b.host())
                                {
                                    host.set_focus(1);
                                }
                            }
                        }
                    }
                    "tab.navigate" | "tab.back" | "tab.forward" | "tab.reload" => {
                        let snap = read_snapshot(&runtime.registry);
                        let mut nav_args = msg.args;
                        if msg.command == "tab.navigate" {
                            if let Some(obj) = nav_args.as_object_mut() {
                                obj.insert(
                                    "search_engine".to_string(),
                                    json!(snap.settings.search_engine),
                                );
                            }
                            if snap.settings.block_trackers {
                                if let Some(raw_url) = nav_args.get("url").and_then(|v| v.as_str()) {
                                    let candidate =
                                        ChromiumEngineModule::normalize_with_search_engine(
                                            raw_url,
                                            &snap.settings.search_engine,
                                        );
                                    if ChromiumEngineModule::should_block_request(&candidate) {
                                        let _ = runtime
                                            .registry
                                            .dispatch("shield.record_block", json!({ "count": 1 }));
                                        runtime.sync_views();
                                        return;
                                    }
                                }
                            }
                        }
                        if let Ok(res) = runtime.registry.dispatch(&msg.command, nav_args) {
                            if let (Some(id), Some(raw_url)) = (
                                res.payload["tab"]["id"].as_u64(),
                                res.payload["tab"]["url"].as_str(),
                            ) {
                                if let Some(browser) = runtime.tab_browsers.get(&id) {
                                    if msg.command == "tab.reload" {
                                        browser.reload();
                                    } else if let Some(frame) = browser.main_frame() {
                                        let target_url = runtime.browser_url_for(raw_url);
                                        let cef_url = cef::CefString::from(target_url.as_str());
                                        frame.load_url(Some(&cef_url));
                                    }
                                }
                            }
                        }
                    }
                    "tab.zoom_in" | "tab.zoom_out" | "tab.zoom_reset" => {
                        if let Ok(res) = runtime.registry.dispatch(&msg.command, msg.args) {
                            if let (Some(id), Some(zoom)) = (
                                res.payload["tab"]["id"].as_u64(),
                                res.payload["tab"]["zoom_factor"].as_f64(),
                            ) {
                                if let Some(host) =
                                    runtime.tab_browsers.get(&id).and_then(|b| b.host())
                                {
                                    let level = if zoom <= 0.25 { -2.0 } else { zoom.log(1.2) };
                                    host.set_zoom_level(level);
                                }
                            }
                        }
                    }
                    "split.enable" => {
                        let snap = read_snapshot(&runtime.registry);
                        if let Some(other) = snap.tabs.iter().find(|t| t.id != snap.active_id) {
                            runtime.split_pair = Some((snap.active_id, other.id));
                        } else if let Ok(res) = runtime
                            .registry
                            .dispatch("tab.create", json!({ "url": "kestrel://start" }))
                        {
                            if let Some(new_id) = res.payload["tab"]["id"].as_u64() {
                                let _ = runtime
                                    .registry
                                    .dispatch("tab.activate", json!({ "id": snap.active_id }));
                                let updated_snap = read_snapshot(&runtime.registry);
                                let rects = runtime.current_rects(&updated_snap);
                                let resolved = runtime.browser_url_for("kestrel://start");
                                runtime.spawn_cef_child(
                                    BrowserSlot::Tab(new_id),
                                    rects.secondary_viewport.unwrap_or(rects.primary_viewport),
                                    &resolved,
                                    false,
                                    None,
                                );
                                runtime.split_pair = Some((snap.active_id, new_id));
                            }
                        }
                    }
                    "split.clear" => {
                        runtime.split_pair = None;
                    }
                    other => {
                        let _ = runtime.registry.dispatch(other, msg.args);
                    }
                }

                runtime.sync_views();
            }
            _ => {}
        }
    });
}
