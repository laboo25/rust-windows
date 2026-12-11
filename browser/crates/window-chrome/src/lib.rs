pub mod layout;

use core_registry::{BrowserModule, ModuleManifest, RegistryContext, RegistryError, UiSlot};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use ui_tokens::{ThemeMode, UiTokens};

pub use layout::BrowserLayoutRects;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WindowBackdrop {
    MicaAlt,
    Acrylic,
    Solid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChromeState {
    pub frameless: bool,
    pub maximized: bool,
    pub minimized: bool,
    pub backdrop: WindowBackdrop,
    pub theme: ThemeMode,
    pub tab_layout: String,
    pub vertical_collapsed: bool,
    pub corner_radius_px: u8,
}

impl Default for ChromeState {
    fn default() -> Self {
        Self {
            frameless: true,
            maximized: false,
            minimized: false,
            backdrop: WindowBackdrop::MicaAlt,
            theme: ThemeMode::MicaLight,
            tab_layout: "horizontal".to_string(),
            vertical_collapsed: false,
            corner_radius_px: 12,
        }
    }
}

pub struct WindowChromeModule {
    state: RwLock<ChromeState>,
}

impl Default for WindowChromeModule {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowChromeModule {
    pub fn new() -> Self {
        Self {
            state: RwLock::new(ChromeState::default()),
        }
    }

    pub fn snapshot(&self) -> ChromeState {
        self.state.read().clone()
    }

    #[cfg(windows)]
    pub fn apply_win32_dwm_backdrop(hwnd_raw: isize, theme: ThemeMode) {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::Graphics::Dwm::{
            DwmSetWindowAttribute, DWMSBT_TABBEDWINDOW, DWMWA_SYSTEMBACKDROP_TYPE,
            DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
        };

        let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
        let dark_mode: i32 = match theme {
            ThemeMode::ObsidianDark => 1,
            ThemeMode::MicaLight => 0,
        };
        let backdrop_type = DWMSBT_TABBEDWINDOW;
        let corner_pref = DWMWCP_ROUND;

        unsafe {
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                &dark_mode as *const _ as *const _,
                std::mem::size_of_val(&dark_mode) as u32,
            );
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE,
                &backdrop_type as *const _ as *const _,
                std::mem::size_of_val(&backdrop_type) as u32,
            );
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &corner_pref as *const _ as *const _,
                std::mem::size_of_val(&corner_pref) as u32,
            );
        }
    }

    #[cfg(not(windows))]
    pub fn apply_win32_dwm_backdrop(_hwnd_raw: isize, _theme: ThemeMode) {}
}

impl BrowserModule for WindowChromeModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "core.window_chrome".to_string(),
            name: "Windows Custom Chrome".to_string(),
            version: core_registry::APP_VERSION.to_string(),
            description:
                "Frameless Win32 titlebar, DWM Mica Alt backdrop, rounded corners, and multi-webview layout."
                    .to_string(),
            slot: UiSlot::TitleBar,
            enabled_by_default: true,
            commands: vec![
                "window.toggle_maximize".to_string(),
                "window.minimize".to_string(),
                "window.close".to_string(),
                "window.drag".to_string(),
                "window.set_theme".to_string(),
                "window.set_tab_layout".to_string(),
                "window.state".to_string(),
            ],
        }
    }

    fn on_register(&self, ctx: &RegistryContext) -> Result<(), RegistryError> {
        tracing::info!(
            version = %ctx.app_version,
            "Registered Windows custom DWM window chrome module"
        );
        Ok(())
    }

    fn on_command(&self, command: &str, args: Value) -> Result<Value, RegistryError> {
        let mut state = self.state.write();
        match command {
            "window.toggle_maximize" => {
                state.maximized = !state.maximized;
                state.minimized = false;
                Ok(json!({ "state": *state }))
            }
            "window.minimize" => {
                state.minimized = !state.minimized;
                Ok(json!({ "state": *state }))
            }
            "window.close" => Ok(json!({ "close_requested": true })),
            "window.drag" => Ok(json!({ "drag_started": true })),
            "window.set_theme" => {
                let requested = args.get("theme").and_then(|v| v.as_str());
                let mode = match requested {
                    Some("dark") => ThemeMode::ObsidianDark,
                    Some("light") => ThemeMode::MicaLight,
                    _ => match state.theme {
                        ThemeMode::MicaLight => ThemeMode::ObsidianDark,
                        ThemeMode::ObsidianDark => ThemeMode::MicaLight,
                    },
                };
                state.theme = mode;
                let tokens = UiTokens::for_mode(mode);
                Ok(json!({ "state": *state, "tokens": tokens }))
            }
            "window.set_tab_layout" => {
                let layout = match args.get("layout").and_then(|v| v.as_str()) {
                    Some("vertical") => "vertical",
                    Some("horizontal") => "horizontal",
                    _ => {
                        if state.tab_layout == "horizontal" {
                            "vertical"
                        } else {
                            "horizontal"
                        }
                    }
                };
                state.tab_layout = layout.to_string();
                Ok(json!({ "state": *state }))
            }
            "window.state" => Ok(json!({
                "state": *state,
                "tokens": UiTokens::for_mode(state.theme),
            })),
            _ => Err(RegistryError::CommandNotFound(command.to_string())),
        }
    }
}
