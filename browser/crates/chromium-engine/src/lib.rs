use core_registry::{BrowserModule, ModuleManifest, RegistryContext, RegistryError, UiSlot};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use url::Url;

const TRACKER_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "google-analytics.com",
    "googletagmanager.com",
    "scorecardresearch.com",
    "adservice.google.com",
    "connect.facebook.net",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChromiumConfig {
    pub backend: &'static str,
    pub sandbox_enabled: bool,
    pub hardware_gpu: bool,
    pub user_agent: String,
    pub block_third_party_trackers: bool,
}

impl Default for ChromiumConfig {
    fn default() -> Self {
        Self {
            backend: "Bundled Chromium/CEF Multi-Browser",
            sandbox_enabled: true,
            hardware_gpu: true,
            user_agent: format!(
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Kestrel/{}",
                core_registry::APP_VERSION
            ),
            block_third_party_trackers: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabIsland {
    pub id: u64,
    pub name: String,
    pub color: String,
    pub collapsed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserTab {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub pinned: bool,
    pub is_private: bool,
    pub zoom_factor: f64,
    pub blocked_trackers: u64,
    pub history: Vec<String>,
    pub history_index: usize,
    pub group: Option<String>,
    pub island_id: Option<u64>,
}

const ISLAND_COLORS: &[&str] = &["#0067C0", "#0E7490", "#7C3AED", "#059669", "#D97706"];

pub struct ChromiumEngineModule {
    config: ChromiumConfig,
    tabs: RwLock<HashMap<u64, BrowserTab>>,
    tab_order: RwLock<Vec<u64>>,
    islands: RwLock<HashMap<u64, TabIsland>>,
    island_order: RwLock<Vec<u64>>,
    next_island_id: RwLock<u64>,
    recently_closed: RwLock<Vec<BrowserTab>>,
    active_tab_id: RwLock<Option<u64>>,
    next_id: RwLock<u64>,
}

impl Default for ChromiumEngineModule {
    fn default() -> Self {
        Self::new()
    }
}

impl ChromiumEngineModule {
    pub fn new() -> Self {
        let mut initial_tabs = HashMap::new();
        initial_tabs.insert(
            1,
            BrowserTab {
                id: 1,
                title: "Kestrel Start".to_string(),
                url: "kestrel://start".to_string(),
                pinned: true,
                is_private: false,
                zoom_factor: 1.0,
                blocked_trackers: 0,
                history: vec!["kestrel://start".to_string()],
                history_index: 0,
                group: Some("Core".to_string()),
                island_id: Some(1),
            },
        );

        let mut initial_islands = HashMap::new();
        initial_islands.insert(
            1,
            TabIsland {
                id: 1,
                name: "Workspace".to_string(),
                color: ISLAND_COLORS[0].to_string(),
                collapsed: false,
            },
        );

        Self {
            config: ChromiumConfig::default(),
            tabs: RwLock::new(initial_tabs),
            tab_order: RwLock::new(vec![1]),
            islands: RwLock::new(initial_islands),
            island_order: RwLock::new(vec![1]),
            next_island_id: RwLock::new(2),
            recently_closed: RwLock::new(Vec::new()),
            active_tab_id: RwLock::new(Some(1)),
            next_id: RwLock::new(2),
        }
    }

    pub fn should_block_request(url: &str) -> bool {
        let lower = url.to_ascii_lowercase();
        TRACKER_DOMAINS.iter().any(|domain| lower.contains(domain))
    }

    pub fn derive_title(url: &str) -> String {
        match url {
            "kestrel://start" => "Kestrel Start".to_string(),
            "kestrel://registry" => "Module Registry".to_string(),
            "kestrel://bookmarks" => "Bookmarks".to_string(),
            "kestrel://history" => "History".to_string(),
            "kestrel://downloads" => "Downloads".to_string(),
            "kestrel://settings" => "Settings".to_string(),
            "kestrel://extensions" => "Extensions".to_string(),
            "kestrel://controls" => "Control Panel".to_string(),
            other => Url::parse(other)
                .ok()
                .and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string()))
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| other.to_string()),
        }
    }

    pub fn normalize_navigation_target(raw: &str) -> String {
        Self::normalize_with_search_engine(raw, "duckduckgo")
    }

    pub fn normalize_with_search_engine(raw: &str, engine: &str) -> String {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return "kestrel://start".to_string();
        }
        if trimmed.starts_with("kestrel://")
            || trimmed.starts_with("https://")
            || trimmed.starts_with("http://")
        {
            return trimmed.to_string();
        }
        if trimmed.contains('.') && !trimmed.contains(' ') {
            if let Ok(parsed) = Url::parse(&format!("https://{trimmed}")) {
                return parsed.to_string();
            }
        }
        let encoded: String = url::form_urlencoded::byte_serialize(trimmed.as_bytes()).collect();
        match engine {
            "startpage" => format!("https://www.startpage.com/do/search?q={encoded}"),
            "wikipedia" => format!("https://en.wikipedia.org/wiki/Special:Search?search={encoded}"),
            "github" => format!("https://github.com/search?q={encoded}"),
            _ => format!("https://duckduckgo.com/?q={encoded}"),
        }
    }

    pub fn ordered_tabs(&self) -> Vec<BrowserTab> {
        let tabs = self.tabs.read();
        self.tab_order
            .read()
            .iter()
            .filter_map(|id| tabs.get(id).cloned())
            .collect()
    }

    pub fn active_tab_id(&self) -> Option<u64> {
        *self.active_tab_id.read()
    }

    pub fn ordered_islands(&self) -> Vec<TabIsland> {
        let islands = self.islands.read();
        self.island_order
            .read()
            .iter()
            .filter_map(|id| islands.get(id).cloned())
            .collect()
    }

    fn create_tab_internal(
        &self,
        raw_url: &str,
        is_private: bool,
        title: Option<&str>,
        island_id: Option<u64>,
    ) -> BrowserTab {
        let normalized = Self::normalize_navigation_target(raw_url);
        let mut next = self.next_id.write();
        let id = *next;
        *next += 1;

        let tab = BrowserTab {
            id,
            title: title
                .map(|s| s.to_string())
                .unwrap_or_else(|| Self::derive_title(&normalized)),
            url: normalized.clone(),
            pinned: false,
            is_private,
            zoom_factor: 1.0,
            blocked_trackers: 0,
            history: vec![normalized],
            history_index: 0,
            group: if is_private {
                Some("Private".to_string())
            } else {
                None
            },
            island_id,
        };

        self.tabs.write().insert(id, tab.clone());
        self.tab_order.write().push(id);
        *self.active_tab_id.write() = Some(id);
        tab
    }
}

impl BrowserModule for ChromiumEngineModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "core.chromium".to_string(),
            name: "Chromium Engine Host".to_string(),
            version: core_registry::APP_VERSION.to_string(),
            description:
                "Bundled Chromium/CEF renderer, Tab Islands, private tabs, zoom, history, and reopen-closed host."
                    .to_string(),
            slot: UiSlot::Omnibox,
            enabled_by_default: true,
            commands: vec![
                "tab.create".to_string(),
                "tab.create_private".to_string(),
                "tab.duplicate".to_string(),
                "tab.reopen_closed".to_string(),
                "tab.close".to_string(),
                "tab.navigate".to_string(),
                "tab.activate".to_string(),
                "tab.next".to_string(),
                "tab.prev".to_string(),
                "tab.pin".to_string(),
                "tab.sync_url".to_string(),
                "tab.set_title".to_string(),
                "tab.back".to_string(),
                "tab.forward".to_string(),
                "tab.reload".to_string(),
                "tab.zoom_in".to_string(),
                "tab.zoom_out".to_string(),
                "tab.zoom_reset".to_string(),
                "tab.list".to_string(),
                "island.create".to_string(),
                "island.add_tab".to_string(),
                "island.remove_tab".to_string(),
                "island.toggle_collapse".to_string(),
                "island.rename".to_string(),
                "island.list".to_string(),
                "engine.config".to_string(),
            ],
        }
    }

    fn on_register(&self, ctx: &RegistryContext) -> Result<(), RegistryError> {
        tracing::info!(
            version = %ctx.app_version,
            backend = %self.config.backend,
            "Initialized Bundled Chromium/CEF multi-browser engine"
        );
        Ok(())
    }

    fn on_command(&self, command: &str, args: Value) -> Result<Value, RegistryError> {
        match command {
            "tab.create" | "tab.create_private" => {
                let is_private = command == "tab.create_private"
                    || args.get("private").and_then(|v| v.as_bool()).unwrap_or(false);
                let raw_url = args
                    .get("url")
                    .and_then(|v| v.as_str())
                    .unwrap_or("kestrel://start");
                let title = args.get("title").and_then(|v| v.as_str());
                let island_id = args.get("island_id").and_then(|v| v.as_u64());
                let tab = self.create_tab_internal(raw_url, is_private, title, island_id);
                Ok(json!({ "tab": tab }))
            }
            "tab.duplicate" => {
                let id = args
                    .get("id")
                    .and_then(|v| v.as_u64())
                    .or(*self.active_tab_id.read())
                    .ok_or_else(|| RegistryError::ExecutionFailed("no active tab".to_string()))?;
                let src = self
                    .tabs
                    .read()
                    .get(&id)
                    .cloned()
                    .ok_or_else(|| RegistryError::ExecutionFailed("tab not found".to_string()))?;
                let tab =
                    self.create_tab_internal(&src.url, src.is_private, Some(&src.title), src.island_id);
                Ok(json!({ "tab": tab }))
            }
            "tab.reopen_closed" => {
                let closed = self.recently_closed.write().pop();
                if let Some(prev) = closed {
                    let tab = self.create_tab_internal(
                        &prev.url,
                        prev.is_private,
                        Some(&prev.title),
                        prev.island_id,
                    );
                    Ok(json!({ "reopened": true, "tab": tab }))
                } else {
                    Ok(json!({ "reopened": false }))
                }
            }
            "tab.close" => {
                let id = args
                    .get("id")
                    .and_then(|v| v.as_u64())
                    .or(*self.active_tab_id.read())
                    .ok_or_else(|| RegistryError::ExecutionFailed("missing tab id".to_string()))?;

                if self.tabs.read().len() <= 1 {
                    return Ok(json!({ "closed": false, "id": id }));
                }

                let removed = self.tabs.write().remove(&id);
                if let Some(ref tab) = removed {
                    if !tab.is_private {
                        self.recently_closed.write().push(tab.clone());
                    }
                }
                let mut order = self.tab_order.write();
                order.retain(|&x| x != id);
                if *self.active_tab_id.read() == Some(id) {
                    *self.active_tab_id.write() = order.last().copied();
                }
                Ok(json!({
                    "closed": removed.is_some(),
                    "id": id,
                    "active_tab_id": *self.active_tab_id.read()
                }))
            }
            "tab.navigate" => {
                let id = args
                    .get("id")
                    .and_then(|v| v.as_u64())
                    .or(*self.active_tab_id.read())
                    .ok_or_else(|| RegistryError::ExecutionFailed("no active tab".to_string()))?;
                let raw_url = args
                    .get("url")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| RegistryError::ExecutionFailed("missing url".to_string()))?;
                let engine = args
                    .get("search_engine")
                    .and_then(|v| v.as_str())
                    .unwrap_or("duckduckgo");
                let target = Self::normalize_with_search_engine(raw_url, engine);
                let mut tabs = self.tabs.write();
                let tab = tabs
                    .get_mut(&id)
                    .ok_or_else(|| RegistryError::ExecutionFailed("tab not found".to_string()))?;
                tab.history.truncate(tab.history_index + 1);
                tab.history.push(target.clone());
                tab.history_index = tab.history.len() - 1;
                tab.url = target.clone();
                tab.title = Self::derive_title(&target);
                Ok(json!({ "tab": tab.clone() }))
            }
            "tab.activate" => {
                let id = args
                    .get("id")
                    .and_then(|v| v.as_u64())
                    .ok_or_else(|| RegistryError::ExecutionFailed("missing tab id".to_string()))?;
                if !self.tabs.read().contains_key(&id) {
                    return Err(RegistryError::ExecutionFailed("tab not found".to_string()));
                }
                *self.active_tab_id.write() = Some(id);
                Ok(json!({ "active_tab_id": id }))
            }
            "tab.next" | "tab.prev" => {
                let order = self.tab_order.read();
                if order.is_empty() {
                    return Err(RegistryError::ExecutionFailed("no open tabs".to_string()));
                }
                let current = *self.active_tab_id.read();
                let pos = current
                    .and_then(|cid| order.iter().position(|&id| id == cid))
                    .unwrap_or(0);
                let next_pos = if command == "tab.next" {
                    (pos + 1) % order.len()
                } else {
                    (pos + order.len() - 1) % order.len()
                };
                let next_id = order[next_pos];
                *self.active_tab_id.write() = Some(next_id);
                Ok(json!({ "active_tab_id": next_id }))
            }
            "tab.pin" => {
                let id = args
                    .get("id")
                    .and_then(|v| v.as_u64())
                    .or(*self.active_tab_id.read())
                    .ok_or_else(|| RegistryError::ExecutionFailed("missing tab id".to_string()))?;
                let mut tabs = self.tabs.write();
                let tab = tabs
                    .get_mut(&id)
                    .ok_or_else(|| RegistryError::ExecutionFailed("tab not found".to_string()))?;
                tab.pinned = !tab.pinned;
                Ok(json!({ "tab": tab.clone() }))
            }
            "tab.sync_url" => {
                let id = args
                    .get("id")
                    .and_then(|v| v.as_u64())
                    .ok_or_else(|| RegistryError::ExecutionFailed("missing tab id".to_string()))?;
                let raw_url = args
                    .get("url")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim();
                if raw_url.is_empty() {
                    return Ok(json!({ "updated": false }));
                }
                let mut tabs = self.tabs.write();
                let Some(tab) = tabs.get_mut(&id) else {
                    return Ok(json!({ "updated": false }));
                };
                if tab.url == raw_url {
                    return Ok(json!({ "updated": false, "tab": tab.clone() }));
                }
                if tab.history.get(tab.history_index).map(String::as_str) != Some(raw_url) {
                    tab.history.truncate(tab.history_index + 1);
                    tab.history.push(raw_url.to_string());
                    tab.history_index = tab.history.len() - 1;
                }
                tab.url = raw_url.to_string();
                tab.title = Self::derive_title(raw_url);
                Ok(json!({ "updated": true, "tab": tab.clone() }))
            }
            "tab.set_title" => {
                let id = args
                    .get("id")
                    .and_then(|v| v.as_u64())
                    .ok_or_else(|| RegistryError::ExecutionFailed("missing tab id".to_string()))?;
                let title = args
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim();
                if title.is_empty() {
                    return Ok(json!({ "updated": false }));
                }
                let mut tabs = self.tabs.write();
                if let Some(tab) = tabs.get_mut(&id) {
                    tab.title = title.to_string();
                    return Ok(json!({ "updated": true, "tab": tab.clone() }));
                }
                Ok(json!({ "updated": false }))
            }
            "tab.back" => {
                let id = (*self.active_tab_id.read())
                    .ok_or_else(|| RegistryError::ExecutionFailed("no active tab".to_string()))?;
                let mut tabs = self.tabs.write();
                let tab = tabs
                    .get_mut(&id)
                    .ok_or_else(|| RegistryError::ExecutionFailed("tab not found".to_string()))?;
                if tab.history_index > 0 {
                    tab.history_index -= 1;
                    tab.url = tab.history[tab.history_index].clone();
                    tab.title = Self::derive_title(&tab.url);
                }
                Ok(json!({ "tab": tab.clone() }))
            }
            "tab.forward" => {
                let id = (*self.active_tab_id.read())
                    .ok_or_else(|| RegistryError::ExecutionFailed("no active tab".to_string()))?;
                let mut tabs = self.tabs.write();
                let tab = tabs
                    .get_mut(&id)
                    .ok_or_else(|| RegistryError::ExecutionFailed("tab not found".to_string()))?;
                if tab.history_index + 1 < tab.history.len() {
                    tab.history_index += 1;
                    tab.url = tab.history[tab.history_index].clone();
                    tab.title = Self::derive_title(&tab.url);
                }
                Ok(json!({ "tab": tab.clone() }))
            }
            "tab.reload" => {
                let id = (*self.active_tab_id.read())
                    .ok_or_else(|| RegistryError::ExecutionFailed("no active tab".to_string()))?;
                let tabs = self.tabs.read();
                let tab = tabs
                    .get(&id)
                    .ok_or_else(|| RegistryError::ExecutionFailed("tab not found".to_string()))?;
                Ok(json!({ "tab": tab.clone() }))
            }
            "tab.zoom_in" | "tab.zoom_out" | "tab.zoom_reset" => {
                let id = (*self.active_tab_id.read())
                    .ok_or_else(|| RegistryError::ExecutionFailed("no active tab".to_string()))?;
                let mut tabs = self.tabs.write();
                let tab = tabs
                    .get_mut(&id)
                    .ok_or_else(|| RegistryError::ExecutionFailed("tab not found".to_string()))?;
                tab.zoom_factor = match command {
                    "tab.zoom_in" => (tab.zoom_factor + 0.1).min(2.5),
                    "tab.zoom_out" => (tab.zoom_factor - 0.1).max(0.5),
                    _ => 1.0,
                };
                Ok(json!({ "tab": tab.clone() }))
            }
            "tab.list" => Ok(json!({
                "tabs": self.ordered_tabs(),
                "islands": self.ordered_islands(),
                "active_tab_id": *self.active_tab_id.read()
            })),
            "island.create" => {
                let mut next_id = self.next_island_id.write();
                let id = *next_id;
                *next_id += 1;
                let color = ISLAND_COLORS[((id as usize).saturating_sub(1)) % ISLAND_COLORS.len()];
                let name = args
                    .get("name")
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| format!("Island {id}"));
                let island = TabIsland {
                    id,
                    name,
                    color: color.to_string(),
                    collapsed: false,
                };
                self.islands.write().insert(id, island.clone());
                self.island_order.write().push(id);
                if let Some(tab_id) = args.get("tab_id").and_then(|v| v.as_u64()).or(*self.active_tab_id.read()) {
                    if let Some(tab) = self.tabs.write().get_mut(&tab_id) {
                        tab.island_id = Some(id);
                    }
                }
                Ok(json!({ "island": island, "islands": self.ordered_islands() }))
            }
            "island.add_tab" => {
                let island_id = args
                    .get("island_id")
                    .and_then(|v| v.as_u64())
                    .ok_or_else(|| RegistryError::ExecutionFailed("missing island_id".to_string()))?;
                if !self.islands.read().contains_key(&island_id) {
                    return Err(RegistryError::ExecutionFailed("island not found".to_string()));
                }
                let tab_id = args
                    .get("tab_id")
                    .and_then(|v| v.as_u64())
                    .or(*self.active_tab_id.read())
                    .ok_or_else(|| RegistryError::ExecutionFailed("missing tab_id".to_string()))?;
                if let Some(tab) = self.tabs.write().get_mut(&tab_id) {
                    tab.island_id = Some(island_id);
                }
                Ok(json!({ "island_id": island_id, "tab_id": tab_id }))
            }
            "island.remove_tab" => {
                let tab_id = args
                    .get("tab_id")
                    .and_then(|v| v.as_u64())
                    .or(*self.active_tab_id.read())
                    .ok_or_else(|| RegistryError::ExecutionFailed("missing tab_id".to_string()))?;
                if let Some(tab) = self.tabs.write().get_mut(&tab_id) {
                    tab.island_id = None;
                }
                Ok(json!({ "tab_id": tab_id }))
            }
            "island.toggle_collapse" => {
                let island_id = args
                    .get("id")
                    .and_then(|v| v.as_u64())
                    .ok_or_else(|| RegistryError::ExecutionFailed("missing island id".to_string()))?;
                let mut islands = self.islands.write();
                let island = islands
                    .get_mut(&island_id)
                    .ok_or_else(|| RegistryError::ExecutionFailed("island not found".to_string()))?;
                island.collapsed = !island.collapsed;
                Ok(json!({ "island": island.clone() }))
            }
            "island.rename" => {
                let island_id = args
                    .get("id")
                    .and_then(|v| v.as_u64())
                    .ok_or_else(|| RegistryError::ExecutionFailed("missing island id".to_string()))?;
                let name = args
                    .get("name")
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| RegistryError::ExecutionFailed("missing island name".to_string()))?;
                let mut islands = self.islands.write();
                let island = islands
                    .get_mut(&island_id)
                    .ok_or_else(|| RegistryError::ExecutionFailed("island not found".to_string()))?;
                island.name = name;
                Ok(json!({ "island": island.clone() }))
            }
            "island.list" => Ok(json!({ "islands": self.ordered_islands() })),
            "engine.config" => Ok(json!(self.config)),
            _ => Err(RegistryError::CommandNotFound(command.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_urls_and_search_engines() {
        assert_eq!(
            ChromiumEngineModule::normalize_navigation_target(""),
            "kestrel://start"
        );
        assert_eq!(
            ChromiumEngineModule::normalize_navigation_target("rust-lang.org"),
            "https://rust-lang.org/"
        );
        assert_eq!(
            ChromiumEngineModule::normalize_with_search_engine("rust webview", "github"),
            "https://github.com/search?q=rust+webview"
        );
    }

    #[test]
    fn supports_private_reopen_and_zoom() {
        let engine = ChromiumEngineModule::new();
        let created = engine
            .on_command("tab.create", json!({ "url": "rust-lang.org" }))
            .unwrap();
        let id = created["tab"]["id"].as_u64().unwrap();

        let zoomed = engine.on_command("tab.zoom_in", json!({})).unwrap();
        assert!((zoomed["tab"]["zoom_factor"].as_f64().unwrap() - 1.1).abs() < 0.01);

        engine.on_command("tab.close", json!({ "id": id })).unwrap();
        let reopened = engine.on_command("tab.reopen_closed", json!({})).unwrap();
        assert_eq!(reopened["reopened"], json!(true));
        assert_eq!(reopened["tab"]["url"], json!("https://rust-lang.org/"));

        let priv_tab = engine.on_command("tab.create_private", json!({})).unwrap();
        assert_eq!(priv_tab["tab"]["is_private"], json!(true));

        let next = engine.on_command("tab.next", json!({})).unwrap();
        assert!(next["active_tab_id"].as_u64().is_some());

        let closed_active = engine.on_command("tab.close", json!({})).unwrap();
        assert_eq!(closed_active["closed"], json!(true));

        let island = engine
            .on_command("island.create", json!({ "name": "Research" }))
            .unwrap();
        let island_id = island["island"]["id"].as_u64().unwrap();
        let collapsed = engine
            .on_command("island.toggle_collapse", json!({ "id": island_id }))
            .unwrap();
        assert_eq!(collapsed["island"]["collapsed"], json!(true));

        let synced = engine
            .on_command(
                "tab.sync_url",
                json!({ "id": 1, "url": "https://example.org/docs" }),
            )
            .unwrap();
        assert_eq!(synced["updated"], json!(true));
        assert_eq!(synced["tab"]["url"], json!("https://example.org/docs"));
        let back = engine.on_command("tab.back", json!({})).unwrap();
        assert_eq!(back["tab"]["url"], json!("kestrel://start"));
    }
}
