use core_registry::{
    BrowserModule, ModuleManifest, ModuleRegistry, RegistryContext, RegistryError, UiSlot,
};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn kestrel_data_dir() -> PathBuf {
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(local).join("KestrelBrowser");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".local/share/kestrel-browser");
    }
    std::env::temp_dir().join("kestrel-browser")
}

pub fn default_downloads_dir() -> PathBuf {
    if let Some(profile) = std::env::var_os("USERPROFILE") {
        return PathBuf::from(profile).join("Downloads");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join("Downloads");
    }
    std::env::temp_dir()
}

fn unix_timestamp_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn load_json_or_default<T: for<'de> Deserialize<'de> + Default>(path: &Path) -> T {
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<T>(&raw).ok())
        .unwrap_or_default()
}

fn save_json<T: Serialize + ?Sized>(path: &Path, value: &T) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(serialized) = serde_json::to_string_pretty(value) {
        let _ = fs::write(path, serialized);
    }
}

pub struct VerticalTabsModule {
    collapsed: RwLock<bool>,
}

impl VerticalTabsModule {
    pub fn new() -> Self {
        Self {
            collapsed: RwLock::new(false),
        }
    }
}

impl Default for VerticalTabsModule {
    fn default() -> Self {
        Self::new()
    }
}

impl BrowserModule for VerticalTabsModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "mod.vertical_tabs".to_string(),
            name: "Vertical Tab Rail".to_string(),
            version: core_registry::APP_VERSION.to_string(),
            description: "Collapsible vertical tab tree with workspace tab groups.".to_string(),
            slot: UiSlot::TabStrip,
            enabled_by_default: true,
            commands: vec!["tabs.toggle_rail".to_string()],
        }
    }

    fn on_register(&self, _ctx: &RegistryContext) -> Result<(), RegistryError> {
        Ok(())
    }

    fn on_command(&self, command: &str, _args: Value) -> Result<Value, RegistryError> {
        match command {
            "tabs.toggle_rail" => {
                let mut collapsed = self.collapsed.write();
                *collapsed = !*collapsed;
                Ok(json!({ "collapsed": *collapsed }))
            }
            _ => Err(RegistryError::CommandNotFound(command.to_string())),
        }
    }
}

pub struct SplitViewModule {
    active_split: RwLock<Option<(u64, u64)>>,
}

impl SplitViewModule {
    pub fn new() -> Self {
        Self {
            active_split: RwLock::new(None),
        }
    }
}

impl Default for SplitViewModule {
    fn default() -> Self {
        Self::new()
    }
}

impl BrowserModule for SplitViewModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "mod.split_view".to_string(),
            name: "Split Viewport".to_string(),
            version: core_registry::APP_VERSION.to_string(),
            description: "Side-by-side dual Chromium viewport tiling inside one window."
                .to_string(),
            slot: UiSlot::ContentOverlay,
            enabled_by_default: true,
            commands: vec!["split.enable".to_string(), "split.clear".to_string()],
        }
    }

    fn on_register(&self, _ctx: &RegistryContext) -> Result<(), RegistryError> {
        Ok(())
    }

    fn on_command(&self, command: &str, args: Value) -> Result<Value, RegistryError> {
        match command {
            "split.enable" => {
                let left = args.get("left").and_then(|v| v.as_u64()).unwrap_or(1);
                let right = args.get("right").and_then(|v| v.as_u64()).unwrap_or(2);
                *self.active_split.write() = Some((left, right));
                Ok(json!({ "split": [left, right] }))
            }
            "split.clear" => {
                *self.active_split.write() = None;
                Ok(json!({ "split": null }))
            }
            _ => Err(RegistryError::CommandNotFound(command.to_string())),
        }
    }
}

pub struct PrivacyShieldModule {
    blocked_count: RwLock<u64>,
}

impl PrivacyShieldModule {
    pub fn new() -> Self {
        Self {
            blocked_count: RwLock::new(0),
        }
    }
}

impl Default for PrivacyShieldModule {
    fn default() -> Self {
        Self::new()
    }
}

impl BrowserModule for PrivacyShieldModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "mod.privacy_shield".to_string(),
            name: "Tracker & Script Shield".to_string(),
            version: core_registry::APP_VERSION.to_string(),
            description:
                "Zero-telemetry Chromium request filter blocking trackers and ad beacons."
                    .to_string(),
            slot: UiSlot::ToolbarAction,
            enabled_by_default: true,
            commands: vec!["shield.stats".to_string(), "shield.record_block".to_string()],
        }
    }

    fn on_register(&self, _ctx: &RegistryContext) -> Result<(), RegistryError> {
        Ok(())
    }

    fn on_command(&self, command: &str, args: Value) -> Result<Value, RegistryError> {
        match command {
            "shield.stats" => Ok(json!({ "blocked": *self.blocked_count.read() })),
            "shield.record_block" => {
                let delta = args.get("count").and_then(|v| v.as_u64()).unwrap_or(1);
                let mut count = self.blocked_count.write();
                *count += delta;
                Ok(json!({ "blocked": *count }))
            }
            _ => Err(RegistryError::CommandNotFound(command.to_string())),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BookmarkItem {
    pub title: String,
    pub url: String,
    pub created_at: u64,
}

pub struct BookmarksModule {
    storage_path: PathBuf,
    items: RwLock<Vec<BookmarkItem>>,
}

impl BookmarksModule {
    pub fn new() -> Self {
        Self::with_dir(&kestrel_data_dir())
    }

    pub fn with_dir(dir: &Path) -> Self {
        let path = dir.join("bookmarks.json");
        let mut items: Vec<BookmarkItem> = load_json_or_default(&path);
        if items.is_empty() && !path.exists() {
            items = vec![
                BookmarkItem {
                    title: "Rust Lang".to_string(),
                    url: "https://www.rust-lang.org/".to_string(),
                    created_at: unix_timestamp_secs(),
                },
                BookmarkItem {
                    title: "DuckDuckGo".to_string(),
                    url: "https://duckduckgo.com/".to_string(),
                    created_at: unix_timestamp_secs(),
                },
                BookmarkItem {
                    title: "Registry".to_string(),
                    url: "kestrel://registry".to_string(),
                    created_at: unix_timestamp_secs(),
                },
            ];
        }
        Self {
            storage_path: path,
            items: RwLock::new(items),
        }
    }
}

impl Default for BookmarksModule {
    fn default() -> Self {
        Self::new()
    }
}

impl BrowserModule for BookmarksModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "mod.bookmarks".to_string(),
            name: "Bookmarks Manager".to_string(),
            version: core_registry::APP_VERSION.to_string(),
            description: "Persistent bookmarks bar and saved favorites manager.".to_string(),
            slot: UiSlot::ToolbarAction,
            enabled_by_default: true,
            commands: vec![
                "bookmark.add".to_string(),
                "bookmark.remove".to_string(),
                "bookmark.toggle".to_string(),
                "bookmark.list".to_string(),
            ],
        }
    }

    fn on_register(&self, _ctx: &RegistryContext) -> Result<(), RegistryError> {
        Ok(())
    }

    fn on_command(&self, command: &str, args: Value) -> Result<Value, RegistryError> {
        let mut items = self.items.write();
        match command {
            "bookmark.add" => {
                let url = args
                    .get("url")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| RegistryError::ExecutionFailed("missing url".to_string()))?;
                let title = args
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or(url);
                if !items.iter().any(|b| b.url == url) {
                    items.push(BookmarkItem {
                        title: title.to_string(),
                        url: url.to_string(),
                        created_at: unix_timestamp_secs(),
                    });
                    save_json(&self.storage_path, &*items);
                }
                Ok(json!({ "bookmarks": *items }))
            }
            "bookmark.remove" => {
                let url = args
                    .get("url")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| RegistryError::ExecutionFailed("missing url".to_string()))?;
                items.retain(|b| b.url != url);
                save_json(&self.storage_path, &*items);
                Ok(json!({ "bookmarks": *items }))
            }
            "bookmark.toggle" => {
                let url = args
                    .get("url")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| RegistryError::ExecutionFailed("missing url".to_string()))?;
                let title = args
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or(url);
                let bookmarked = if let Some(idx) = items.iter().position(|b| b.url == url) {
                    items.remove(idx);
                    false
                } else {
                    items.push(BookmarkItem {
                        title: title.to_string(),
                        url: url.to_string(),
                        created_at: unix_timestamp_secs(),
                    });
                    true
                };
                save_json(&self.storage_path, &*items);
                Ok(json!({ "bookmarked": bookmarked, "bookmarks": *items }))
            }
            "bookmark.list" => Ok(json!({ "bookmarks": *items })),
            _ => Err(RegistryError::CommandNotFound(command.to_string())),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub title: String,
    pub url: String,
    pub visited_at: u64,
}

pub struct HistoryModule {
    storage_path: PathBuf,
    entries: RwLock<Vec<HistoryEntry>>,
}

impl HistoryModule {
    pub fn new() -> Self {
        Self::with_dir(&kestrel_data_dir())
    }

    pub fn with_dir(dir: &Path) -> Self {
        let path = dir.join("history.json");
        let entries = load_json_or_default(&path);
        Self {
            storage_path: path,
            entries: RwLock::new(entries),
        }
    }
}

impl Default for HistoryModule {
    fn default() -> Self {
        Self::new()
    }
}

impl BrowserModule for HistoryModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "mod.history".to_string(),
            name: "Browsing History".to_string(),
            version: core_registry::APP_VERSION.to_string(),
            description: "Local chronological visit history excluding private tabs.".to_string(),
            slot: UiSlot::Sidebar,
            enabled_by_default: true,
            commands: vec![
                "history.record".to_string(),
                "history.list".to_string(),
                "history.search".to_string(),
                "history.clear".to_string(),
            ],
        }
    }

    fn on_register(&self, _ctx: &RegistryContext) -> Result<(), RegistryError> {
        Ok(())
    }

    fn on_command(&self, command: &str, args: Value) -> Result<Value, RegistryError> {
        let mut entries = self.entries.write();
        match command {
            "history.record" => {
                let url = args.get("url").and_then(|v| v.as_str()).unwrap_or("");
                if url.is_empty() || url.starts_with("kestrel://") {
                    return Ok(json!({ "recorded": false }));
                }
                let title = args
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or(url);
                entries.insert(
                    0,
                    HistoryEntry {
                        title: title.to_string(),
                        url: url.to_string(),
                        visited_at: unix_timestamp_secs(),
                    },
                );
                entries.truncate(500);
                save_json(&self.storage_path, &*entries);
                Ok(json!({ "recorded": true, "count": entries.len() }))
            }
            "history.list" => Ok(json!({ "entries": *entries })),
            "history.search" => {
                let query = args
                    .get("query")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                let matches: Vec<HistoryEntry> = entries
                    .iter()
                    .filter(|e| {
                        e.url.to_ascii_lowercase().contains(&query)
                            || e.title.to_ascii_lowercase().contains(&query)
                    })
                    .cloned()
                    .collect();
                Ok(json!({ "entries": matches }))
            }
            "history.clear" => {
                entries.clear();
                save_json(&self.storage_path, &*entries);
                Ok(json!({ "cleared": true }))
            }
            _ => Err(RegistryError::CommandNotFound(command.to_string())),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadItem {
    pub url: String,
    pub path: String,
    pub status: String,
    pub started_at: u64,
}

pub struct DownloadsModule {
    storage_path: PathBuf,
    items: RwLock<Vec<DownloadItem>>,
}

impl DownloadsModule {
    pub fn new() -> Self {
        Self::with_dir(&kestrel_data_dir())
    }

    pub fn with_dir(dir: &Path) -> Self {
        let path = dir.join("downloads.json");
        let items = load_json_or_default(&path);
        Self {
            storage_path: path,
            items: RwLock::new(items),
        }
    }
}

impl Default for DownloadsModule {
    fn default() -> Self {
        Self::new()
    }
}

impl BrowserModule for DownloadsModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "mod.downloads".to_string(),
            name: "Download Manager".to_string(),
            version: core_registry::APP_VERSION.to_string(),
            description: "Tracks Chromium file downloads saved to the user Downloads folder."
                .to_string(),
            slot: UiSlot::ToolbarAction,
            enabled_by_default: true,
            commands: vec![
                "download.start".to_string(),
                "download.complete".to_string(),
                "download.list".to_string(),
                "download.clear".to_string(),
            ],
        }
    }

    fn on_register(&self, _ctx: &RegistryContext) -> Result<(), RegistryError> {
        Ok(())
    }

    fn on_command(&self, command: &str, args: Value) -> Result<Value, RegistryError> {
        let mut items = self.items.write();
        match command {
            "download.start" => {
                let url = args.get("url").and_then(|v| v.as_str()).unwrap_or("");
                let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
                items.insert(
                    0,
                    DownloadItem {
                        url: url.to_string(),
                        path: path.to_string(),
                        status: "In Progress".to_string(),
                        started_at: unix_timestamp_secs(),
                    },
                );
                items.truncate(200);
                save_json(&self.storage_path, &*items);
                Ok(json!({ "downloads": *items }))
            }
            "download.complete" => {
                let url = args.get("url").and_then(|v| v.as_str()).unwrap_or("");
                let success = args.get("success").and_then(|v| v.as_bool()).unwrap_or(false);
                if let Some(item) = items.iter_mut().find(|d| d.url == url) {
                    item.status = if success {
                        "Completed".to_string()
                    } else {
                        "Failed".to_string()
                    };
                    save_json(&self.storage_path, &*items);
                }
                Ok(json!({ "downloads": *items }))
            }
            "download.list" => Ok(json!({ "downloads": *items })),
            "download.clear" => {
                items.clear();
                save_json(&self.storage_path, &*items);
                Ok(json!({ "downloads": *items }))
            }
            _ => Err(RegistryError::CommandNotFound(command.to_string())),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserSettings {
    pub search_engine: String,
    pub show_bookmarks_bar: bool,
    pub block_trackers: bool,
}

impl Default for BrowserSettings {
    fn default() -> Self {
        Self {
            search_engine: "duckduckgo".to_string(),
            show_bookmarks_bar: true,
            block_trackers: true,
        }
    }
}

pub struct SettingsModule {
    storage_path: PathBuf,
    settings: RwLock<BrowserSettings>,
}

impl SettingsModule {
    pub fn new() -> Self {
        Self::with_dir(&kestrel_data_dir())
    }

    pub fn with_dir(dir: &Path) -> Self {
        let path = dir.join("settings.json");
        let settings = load_json_or_default(&path);
        Self {
            storage_path: path,
            settings: RwLock::new(settings),
        }
    }
}

impl Default for SettingsModule {
    fn default() -> Self {
        Self::new()
    }
}

impl BrowserModule for SettingsModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "mod.settings".to_string(),
            name: "Browser Settings".to_string(),
            version: core_registry::APP_VERSION.to_string(),
            description:
                "Persistent user preferences for search engine, bookmarks bar, and privacy."
                    .to_string(),
            slot: UiSlot::Sidebar,
            enabled_by_default: true,
            commands: vec![
                "settings.get".to_string(),
                "settings.update".to_string(),
                "settings.toggle_bookmarks_bar".to_string(),
            ],
        }
    }

    fn on_register(&self, _ctx: &RegistryContext) -> Result<(), RegistryError> {
        Ok(())
    }

    fn on_command(&self, command: &str, args: Value) -> Result<Value, RegistryError> {
        let mut settings = self.settings.write();
        match command {
            "settings.get" => Ok(json!({ "settings": *settings })),
            "settings.toggle_bookmarks_bar" => {
                settings.show_bookmarks_bar = !settings.show_bookmarks_bar;
                save_json(&self.storage_path, &*settings);
                Ok(json!({ "settings": *settings }))
            }
            "settings.update" => {
                if let Some(engine) = args.get("search_engine").and_then(|v| v.as_str()) {
                    settings.search_engine = engine.to_string();
                }
                if let Some(show_bm) = args.get("show_bookmarks_bar").and_then(|v| v.as_bool()) {
                    settings.show_bookmarks_bar = show_bm;
                }
                if let Some(block) = args.get("block_trackers").and_then(|v| v.as_bool()) {
                    settings.block_trackers = block;
                }
                save_json(&self.storage_path, &*settings);
                Ok(json!({ "settings": *settings }))
            }
            _ => Err(RegistryError::CommandNotFound(command.to_string())),
        }
    }
}

pub struct CommandPaletteModule;

impl BrowserModule for CommandPaletteModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "mod.command_palette".to_string(),
            name: "Command Launcher".to_string(),
            version: core_registry::APP_VERSION.to_string(),
            description: "Keyboard shortcuts and quick browser actions.".to_string(),
            slot: UiSlot::Omnibox,
            enabled_by_default: true,
            commands: vec!["palette.actions".to_string()],
        }
    }

    fn on_register(&self, _ctx: &RegistryContext) -> Result<(), RegistryError> {
        Ok(())
    }

    fn on_command(&self, command: &str, _args: Value) -> Result<Value, RegistryError> {
        match command {
            "palette.actions" => Ok(json!({
                "actions": [
                    { "id": "tab.create", "label": "New Tab", "shortcut": "Ctrl+T" },
                    { "id": "tab.create_private", "label": "New Private Tab", "shortcut": "Ctrl+Shift+N" },
                    { "id": "tab.reopen_closed", "label": "Reopen Closed Tab", "shortcut": "Ctrl+Shift+T" },
                    { "id": "bookmark.toggle", "label": "Bookmark Current Page", "shortcut": "Ctrl+D" },
                    { "id": "window.set_theme", "label": "Toggle Theme", "shortcut": "Alt+T" },
                    { "id": "window.devtools", "label": "Developer Tools", "shortcut": "F12" }
                ]
            })),
            _ => Err(RegistryError::CommandNotFound(command.to_string())),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserExtension {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub enabled: bool,
    pub permissions: Vec<String>,
    #[serde(default)]
    pub path: Option<String>,
}

pub fn extract_chrome_store_id(input: &str) -> Option<String> {
    let trimmed = input.trim();
    let is_cws_id = |s: &str| {
        s.len() == 32
            && s.bytes()
                .all(|b| matches!(b, b'a'..=b'p' | b'A'..=b'P'))
    };
    if is_cws_id(trimmed) {
        return Some(trimmed.to_ascii_lowercase());
    }
    let without_query = trimmed.split(['?', '#']).next().unwrap_or(trimmed);
    for segment in without_query.split('/').rev() {
        if is_cws_id(segment) {
            return Some(segment.to_ascii_lowercase());
        }
    }
    None
}

pub fn crx_extract_zip_bytes(raw: &[u8]) -> Result<&[u8], RegistryError> {
    if raw.len() < 12 || &raw[..4] != b"Cr24" {
        return Err(RegistryError::ExecutionFailed(
            "invalid CRX package header (missing Cr24 magic)".to_string(),
        ));
    }
    let version = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]);
    let zip_offset = match version {
        3 => {
            let header_len = u32::from_le_bytes([raw[8], raw[9], raw[10], raw[11]]) as usize;
            12usize
                .checked_add(header_len)
                .ok_or_else(|| RegistryError::ExecutionFailed("CRX3 header overflow".to_string()))?
        }
        2 => {
            if raw.len() < 16 {
                return Err(RegistryError::ExecutionFailed(
                    "truncated CRX2 header".to_string(),
                ));
            }
            let pubkey_len = u32::from_le_bytes([raw[8], raw[9], raw[10], raw[11]]) as usize;
            let sig_len = u32::from_le_bytes([raw[12], raw[13], raw[14], raw[15]]) as usize;
            16usize
                .checked_add(pubkey_len)
                .and_then(|v| v.checked_add(sig_len))
                .ok_or_else(|| RegistryError::ExecutionFailed("CRX2 header overflow".to_string()))?
        }
        other => {
            return Err(RegistryError::ExecutionFailed(format!(
                "unsupported CRX version {other}"
            )));
        }
    };
    if zip_offset >= raw.len() {
        return Err(RegistryError::ExecutionFailed(
            "CRX payload truncated before ZIP archive".to_string(),
        ));
    }
    Ok(&raw[zip_offset..])
}

fn extract_zip_to_dir(zip_bytes: &[u8], dest_dir: &Path) -> Result<(), RegistryError> {
    use std::io::Cursor;
    let mut archive = zip::ZipArchive::new(Cursor::new(zip_bytes))
        .map_err(|e| RegistryError::ExecutionFailed(format!("invalid extension archive: {e}")))?;
    fs::create_dir_all(dest_dir)
        .map_err(|e| RegistryError::ExecutionFailed(format!("mkdir failed: {e}")))?;

    for idx in 0..archive.len() {
        let mut entry = archive
            .by_index(idx)
            .map_err(|e| RegistryError::ExecutionFailed(format!("zip entry error: {e}")))?;
        let Some(rel_path) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };
        let out_path = dest_dir.join(rel_path);
        if entry.is_dir() {
            fs::create_dir_all(&out_path)
                .map_err(|e| RegistryError::ExecutionFailed(format!("mkdir failed: {e}")))?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| RegistryError::ExecutionFailed(format!("mkdir failed: {e}")))?;
            }
            let mut outfile = fs::File::create(&out_path)
                .map_err(|e| RegistryError::ExecutionFailed(format!("file create error: {e}")))?;
            std::io::copy(&mut entry, &mut outfile)
                .map_err(|e| RegistryError::ExecutionFailed(format!("zip write error: {e}")))?;
        }
    }
    Ok(())
}

fn read_manifest_metadata(ext_dir: &Path) -> Result<BrowserExtension, RegistryError> {
    let manifest_path = ext_dir.join("manifest.json");
    let raw = fs::read_to_string(&manifest_path).map_err(|_| {
        RegistryError::ExecutionFailed("manifest.json not found in extension directory".to_string())
    })?;
    let val: Value = serde_json::from_str(&raw).map_err(|e| {
        RegistryError::ExecutionFailed(format!("invalid manifest.json: {e}"))
    })?;
    let folder_name = ext_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unpacked");
    let name = val
        .get("name")
        .and_then(|v| v.as_str())
        .filter(|s| !s.starts_with("__MSG_"))
        .unwrap_or(folder_name)
        .to_string();
    let version = val
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("1.0.0")
        .to_string();
    let description = val
        .get("description")
        .and_then(|v| v.as_str())
        .filter(|s| !s.starts_with("__MSG_"))
        .unwrap_or("Chromium extension loaded via manifest.json.")
        .to_string();
    let permissions = val
        .get("permissions")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|p| p.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();

    Ok(BrowserExtension {
        id: format!("ext.{folder_name}"),
        name,
        version,
        description,
        enabled: true,
        permissions,
        path: Some(ext_dir.to_string_lossy().to_string()),
    })
}

pub struct ExtensionsModule {
    storage_path: PathBuf,
    extensions_dir: PathBuf,
    extensions: RwLock<Vec<BrowserExtension>>,
}

impl ExtensionsModule {
    pub fn new() -> Self {
        Self::with_dir(&kestrel_data_dir())
    }

    pub fn with_dir(dir: &Path) -> Self {
        let path = dir.join("extensions.json");
        let extensions_dir = dir.join("extensions");
        let mut extensions: Vec<BrowserExtension> = load_json_or_default(&path);
        if extensions.is_empty() && !path.exists() {
            extensions = vec![
                BrowserExtension {
                    id: "ext.privacy_guard".to_string(),
                    name: "Kestrel Tracker Blocker".to_string(),
                    version: "1.0.0".to_string(),
                    description: "Blocks third-party analytics and ad beacon requests."
                        .to_string(),
                    enabled: true,
                    permissions: vec!["webRequestBlocking".to_string()],
                    path: None,
                },
                BrowserExtension {
                    id: "ext.dark_reader".to_string(),
                    name: "Adaptive Dark Pages".to_string(),
                    version: "1.0.0".to_string(),
                    description: "Applies low-glare dark contrast hints on supported websites."
                        .to_string(),
                    enabled: false,
                    permissions: vec!["activeTab".to_string()],
                    path: None,
                },
                BrowserExtension {
                    id: "ext.json_viewer".to_string(),
                    name: "Structured JSON Inspector".to_string(),
                    version: "1.0.0".to_string(),
                    description: "Highlights raw JSON API responses directly inside tabs."
                        .to_string(),
                    enabled: true,
                    permissions: vec!["activeTab".to_string()],
                    path: None,
                },
                BrowserExtension {
                    id: "ext.reader_mode".to_string(),
                    name: "Clean Reader Mode".to_string(),
                    version: "1.0.0".to_string(),
                    description: "Strips clutter for distraction-free article reading."
                        .to_string(),
                    enabled: true,
                    permissions: vec!["activeTab".to_string()],
                    path: None,
                },
            ];
        }
        Self {
            storage_path: path,
            extensions_dir,
            extensions: RwLock::new(extensions),
        }
    }
}

impl Default for ExtensionsModule {
    fn default() -> Self {
        Self::new()
    }
}

impl BrowserModule for ExtensionsModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "mod.extensions".to_string(),
            name: "Extension Box".to_string(),
            version: core_registry::APP_VERSION.to_string(),
            description: "Installs Chrome Web Store (.crx) and unpacked manifest.json extensions into bundled Chromium/CEF."
                .to_string(),
            slot: UiSlot::ToolbarAction,
            enabled_by_default: true,
            commands: vec![
                "extension.list".to_string(),
                "extension.toggle".to_string(),
                "extension.install".to_string(),
                "extension.install_crx".to_string(),
                "extension.install_unpacked".to_string(),
                "extension.remove".to_string(),
            ],
        }
    }

    fn on_register(&self, _ctx: &RegistryContext) -> Result<(), RegistryError> {
        Ok(())
    }

    fn on_command(&self, command: &str, args: Value) -> Result<Value, RegistryError> {
        match command {
            "extension.list" => {
                let extensions = self.extensions.read();
                Ok(json!({ "extensions": *extensions }))
            }
            "extension.toggle" => {
                let id = args
                    .get("id")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| RegistryError::ExecutionFailed("missing extension id".to_string()))?;
                let mut extensions = self.extensions.write();
                let updated = {
                    let ext = extensions
                        .iter_mut()
                        .find(|e| e.id == id)
                        .ok_or_else(|| {
                            RegistryError::ExecutionFailed("extension not found".to_string())
                        })?;
                    ext.enabled = !ext.enabled;
                    ext.clone()
                };
                save_json(&self.storage_path, extensions.as_slice());
                Ok(json!({ "extension": updated, "extensions": *extensions }))
            }
            "extension.install" => {
                let name = args
                    .get("name")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| RegistryError::ExecutionFailed("missing extension name".to_string()))?;
                if extract_chrome_store_id(name).is_some() {
                    return self.on_command("extension.install_crx", json!({ "source": name }));
                }
                let description = args
                    .get("description")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Custom user extension loaded locally.")
                    .to_string();
                let slug = name
                    .to_ascii_lowercase()
                    .chars()
                    .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                    .collect::<String>();
                let id = format!("ext.{slug}");
                let mut extensions = self.extensions.write();
                if !extensions.iter().any(|e| e.id == id) {
                    extensions.push(BrowserExtension {
                        id,
                        name: name.to_string(),
                        version: "0.2.0".to_string(),
                        description,
                        enabled: true,
                        permissions: vec!["activeTab".to_string()],
                        path: None,
                    });
                    save_json(&self.storage_path, extensions.as_slice());
                }
                Ok(json!({ "extensions": *extensions }))
            }
            "extension.install_crx" => {
                let source = args
                    .get("source")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| {
                        RegistryError::ExecutionFailed("missing Chrome Web Store URL or ID".to_string())
                    })?;
                let store_id = extract_chrome_store_id(source).ok_or_else(|| {
                    RegistryError::ExecutionFailed(
                        "invalid Chrome Web Store URL or 32-char extension ID".to_string(),
                    )
                })?;
                let crx_url = format!(
                    "https://clients2.google.com/service/update2/crx?response=redirect&acceptformat=crx2,crx3&prodversion=135.0.0.0&x=id%3D{store_id}%26uc"
                );
                let resp = ureq::get(&crx_url)
                    .set(
                        "User-Agent",
                        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/135.0.0.0 Safari/537.36",
                    )
                    .call()
                    .map_err(|e| {
                        RegistryError::ExecutionFailed(format!("CRX download failed: {e}"))
                    })?;
                use std::io::Read;
                let mut raw_bytes = Vec::new();
                resp.into_reader()
                    .take(64 * 1024 * 1024)
                    .read_to_end(&mut raw_bytes)
                    .map_err(|e| {
                        RegistryError::ExecutionFailed(format!("CRX read failed: {e}"))
                    })?;

                let zip_slice = crx_extract_zip_bytes(&raw_bytes)?;
                let target_dir = self.extensions_dir.join(&store_id);
                if target_dir.exists() {
                    let _ = fs::remove_dir_all(&target_dir);
                }
                extract_zip_to_dir(zip_slice, &target_dir)?;

                let mut parsed = read_manifest_metadata(&target_dir)?;
                parsed.id = format!("cws.{store_id}");

                let mut extensions = self.extensions.write();
                extensions.retain(|e| e.id != parsed.id);
                extensions.push(parsed.clone());
                save_json(&self.storage_path, extensions.as_slice());
                Ok(json!({ "extension": parsed, "extensions": *extensions }))
            }
            "extension.install_unpacked" => {
                let raw_path = args
                    .get("path")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| RegistryError::ExecutionFailed("missing folder path".to_string()))?;
                let dir = PathBuf::from(raw_path);
                let parsed = read_manifest_metadata(&dir)?;
                let mut extensions = self.extensions.write();
                extensions.retain(|e| e.id != parsed.id);
                extensions.push(parsed.clone());
                save_json(&self.storage_path, extensions.as_slice());
                Ok(json!({ "extension": parsed, "extensions": *extensions }))
            }
            "extension.remove" => {
                let id = args
                    .get("id")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| RegistryError::ExecutionFailed("missing extension id".to_string()))?;
                let mut extensions = self.extensions.write();
                extensions.retain(|e| e.id != id);
                save_json(&self.storage_path, extensions.as_slice());
                Ok(json!({ "extensions": *extensions }))
            }
            _ => Err(RegistryError::CommandNotFound(command.to_string())),
        }
    }
}

pub fn register_all_builtin_modules(registry: &ModuleRegistry) -> Result<(), RegistryError> {
    registry.register(Arc::new(VerticalTabsModule::new()))?;
    registry.register(Arc::new(SplitViewModule::new()))?;
    registry.register(Arc::new(PrivacyShieldModule::new()))?;
    registry.register(Arc::new(BookmarksModule::new()))?;
    registry.register(Arc::new(HistoryModule::new()))?;
    registry.register(Arc::new(DownloadsModule::new()))?;
    registry.register(Arc::new(SettingsModule::new()))?;
    registry.register(Arc::new(ExtensionsModule::new()))?;
    registry.register(Arc::new(CommandPaletteModule))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kestrel-test-{name}-{}", unix_timestamp_secs()));
        let _ = fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn manages_bookmarks_history_downloads_and_settings() {
        let dir = test_temp_dir("modules");
        let bm = BookmarksModule::with_dir(&dir);
        let toggled = bm
            .on_command(
                "bookmark.toggle",
                json!({ "url": "https://example.org", "title": "Example" }),
            )
            .unwrap();
        assert_eq!(toggled["bookmarked"], json!(true));

        let hist = HistoryModule::with_dir(&dir);
        hist.on_command(
            "history.record",
            json!({ "url": "https://example.org", "title": "Example" }),
        )
        .unwrap();
        let search = hist
            .on_command("history.search", json!({ "query": "example" }))
            .unwrap();
        assert_eq!(search["entries"].as_array().unwrap().len(), 1);

        let dl = DownloadsModule::with_dir(&dir);
        dl.on_command(
            "download.start",
            json!({ "url": "https://example.org/app.zip", "path": "Downloads/app.zip" }),
        )
        .unwrap();
        let done = dl
            .on_command(
                "download.complete",
                json!({ "url": "https://example.org/app.zip", "success": true }),
            )
            .unwrap();
        assert_eq!(done["downloads"][0]["status"], json!("Completed"));

        let settings = SettingsModule::with_dir(&dir);
        let updated = settings
            .on_command("settings.update", json!({ "search_engine": "startpage" }))
            .unwrap();
        assert_eq!(updated["settings"]["search_engine"], json!("startpage"));

        let ext = ExtensionsModule::with_dir(&dir);
        let installed = ext
            .on_command("extension.install", json!({ "name": "Dev Helper" }))
            .unwrap();
        assert!(installed["extensions"].as_array().unwrap().len() >= 5);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn extracts_chrome_store_id_and_unpacks_crx3_manifest() {
        let url = "https://chromewebstore.google.com/detail/ublock-origin/cjpalhdlnbpafiamejdnhcphjbkeiagm?hl=en";
        assert_eq!(
            extract_chrome_store_id(url).as_deref(),
            Some("cjpalhdlnbpafiamejdnhcphjbkeiagm")
        );

        let mut zip_buf = std::io::Cursor::new(Vec::new());
        {
            use std::io::Write;
            let mut writer = zip::ZipWriter::new(&mut zip_buf);
            let opts = zip::write::SimpleFileOptions::default();
            writer.start_file("manifest.json", opts).unwrap();
            writer
                .write_all(
                    br#"{"manifest_version":3,"name":"Test CRX","version":"1.2.3","permissions":["storage"]}"#,
                )
                .unwrap();
            writer.finish().unwrap();
        }
        let zip_bytes = zip_buf.into_inner();
        let mut crx3 = Vec::new();
        crx3.extend_from_slice(b"Cr24");
        crx3.extend_from_slice(&3u32.to_le_bytes());
        crx3.extend_from_slice(&4u32.to_le_bytes());
        crx3.extend_from_slice(&[0u8; 4]);
        crx3.extend_from_slice(&zip_bytes);

        let extracted_zip = crx_extract_zip_bytes(&crx3).unwrap();
        let dir = test_temp_dir("crx3");
        let unpacked = dir.join("cjpalhdlnbpafiamejdnhcphjbkeiagm");
        extract_zip_to_dir(extracted_zip, &unpacked).unwrap();

        let ext = ExtensionsModule::with_dir(&dir);
        let loaded = ext
            .on_command(
                "extension.install_unpacked",
                json!({ "path": unpacked.to_string_lossy() }),
            )
            .unwrap();
        assert_eq!(loaded["extension"]["name"], json!("Test CRX"));
        assert_eq!(loaded["extension"]["version"], json!("1.2.3"));

        let _ = fs::remove_dir_all(&dir);
    }
}
