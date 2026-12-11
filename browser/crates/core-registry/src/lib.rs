use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Error)]
pub enum RegistryError {
    #[error("module '{0}' is already registered")]
    DuplicateModule(String),
    #[error("module '{0}' was not found")]
    ModuleNotFound(String),
    #[error("command '{0}' is not registered")]
    CommandNotFound(String),
    #[error("command execution failed: {0}")]
    ExecutionFailed(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UiSlot {
    TitleBar,
    TabStrip,
    Omnibox,
    Sidebar,
    ToolbarAction,
    ContentOverlay,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub slot: UiSlot,
    pub enabled_by_default: bool,
    pub commands: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResponse {
    pub module_id: String,
    pub command: String,
    pub payload: Value,
}

pub trait BrowserModule: Send + Sync {
    fn manifest(&self) -> ModuleManifest;
    fn on_register(&self, ctx: &RegistryContext) -> Result<(), RegistryError>;
    fn on_command(&self, command: &str, args: Value) -> Result<Value, RegistryError>;
}

#[derive(Clone, Default)]
pub struct RegistryContext {
    pub app_version: String,
}

impl RegistryContext {
    pub fn new() -> Self {
        Self {
            app_version: APP_VERSION.to_string(),
        }
    }
}

pub struct ModuleRegistry {
    context: RegistryContext,
    modules: RwLock<HashMap<String, Arc<dyn BrowserModule>>>,
    command_index: RwLock<HashMap<String, String>>,
    enabled_state: RwLock<HashMap<String, bool>>,
    insertion_order: RwLock<Vec<String>>,
}

impl Default for ModuleRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl ModuleRegistry {
    pub fn new() -> Self {
        Self {
            context: RegistryContext::new(),
            modules: RwLock::new(HashMap::new()),
            command_index: RwLock::new(HashMap::new()),
            enabled_state: RwLock::new(HashMap::new()),
            insertion_order: RwLock::new(Vec::new()),
        }
    }

    pub fn app_version(&self) -> &str {
        &self.context.app_version
    }

    pub fn register(&self, module: Arc<dyn BrowserModule>) -> Result<(), RegistryError> {
        let manifest = module.manifest();
        let id = manifest.id.clone();

        {
            let modules = self.modules.read();
            if modules.contains_key(&id) {
                return Err(RegistryError::DuplicateModule(id));
            }
        }

        module.on_register(&self.context)?;

        {
            let mut modules = self.modules.write();
            let mut cmds = self.command_index.write();
            let mut enabled = self.enabled_state.write();
            let mut order = self.insertion_order.write();

            for cmd in &manifest.commands {
                cmds.insert(cmd.clone(), id.clone());
            }
            enabled.insert(id.clone(), manifest.enabled_by_default);
            order.push(id.clone());
            modules.insert(id, module);
        }

        Ok(())
    }

    pub fn set_enabled(&self, module_id: &str, enabled: bool) -> Result<(), RegistryError> {
        let modules = self.modules.read();
        if !modules.contains_key(module_id) {
            return Err(RegistryError::ModuleNotFound(module_id.to_string()));
        }
        self.enabled_state
            .write()
            .insert(module_id.to_string(), enabled);
        Ok(())
    }

    pub fn dispatch(&self, command: &str, args: Value) -> Result<CommandResponse, RegistryError> {
        let module_id = self
            .command_index
            .read()
            .get(command)
            .cloned()
            .ok_or_else(|| RegistryError::CommandNotFound(command.to_string()))?;

        let is_enabled = self
            .enabled_state
            .read()
            .get(&module_id)
            .copied()
            .unwrap_or(false);

        if !is_enabled {
            return Err(RegistryError::ExecutionFailed(format!(
                "module '{module_id}' is disabled"
            )));
        }

        let module = self
            .modules
            .read()
            .get(&module_id)
            .cloned()
            .ok_or_else(|| RegistryError::ModuleNotFound(module_id.clone()))?;

        let payload = module.on_command(command, args)?;
        Ok(CommandResponse {
            module_id,
            command: command.to_string(),
            payload,
        })
    }

    pub fn list_manifests(&self) -> Vec<(ModuleManifest, bool)> {
        let modules = self.modules.read();
        let enabled = self.enabled_state.read();
        let order = self.insertion_order.read();

        order
            .iter()
            .filter_map(|id| {
                modules.get(id).map(|m| {
                    let active = enabled.get(id).copied().unwrap_or(false);
                    (m.manifest(), active)
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    struct DummyModule;

    impl BrowserModule for DummyModule {
        fn manifest(&self) -> ModuleManifest {
            ModuleManifest {
                id: "test.dummy".to_string(),
                name: "Dummy".to_string(),
                version: APP_VERSION.to_string(),
                description: "Test module".to_string(),
                slot: UiSlot::ToolbarAction,
                enabled_by_default: true,
                commands: vec!["dummy.ping".to_string()],
            }
        }

        fn on_register(&self, _ctx: &RegistryContext) -> Result<(), RegistryError> {
            Ok(())
        }

        fn on_command(&self, command: &str, _args: Value) -> Result<Value, RegistryError> {
            match command {
                "dummy.ping" => Ok(json!({ "pong": true })),
                _ => Err(RegistryError::CommandNotFound(command.to_string())),
            }
        }
    }

    #[test]
    fn registers_and_dispatches_commands() {
        let registry = ModuleRegistry::new();
        registry.register(Arc::new(DummyModule)).unwrap();
        let res = registry.dispatch("dummy.ping", json!({})).unwrap();
        assert_eq!(res.payload["pong"], json!(true));

        registry.set_enabled("test.dummy", false).unwrap();
        assert!(registry.dispatch("dummy.ping", json!({})).is_err());
    }
}

