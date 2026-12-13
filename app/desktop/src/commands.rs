//! Traduz as mensagens das telas em chamadas aos casos de uso.

use std::sync::{Arc, Mutex, RwLock};

use salamandra_driver_redragon::custom::CustomActions;
use salamandra_driver_redragon::events::Os;
use salamandra_driver_redragon::keyboard::{Keyboard, KeyboardConfig};
use salamandra_driver_redragon::Error;
use salamandra_usecases::ports::{Files, MouseGateway};
use salamandra_usecases::{Configurator, GameLight, Keys, Lighting, Settings};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};

pub struct Backend<G: MouseGateway, F: Files + Clone> {
    pub configurator: Configurator<G>,
    files: F,
    settings: Settings<F>,
    /// Ações do mouse em vigor, lidas pelo serviço.
    pub actions: Arc<RwLock<CustomActions>>,
    /// Regras do teclado em vigor, lidas pela escuta do teclado.
    pub keyboard: Arc<Mutex<Keyboard>>,
    light: Lighting,
    keys: Keys,
    game_light: GameLight<F>,
}

impl<G: MouseGateway, F: Files + Clone> Backend<G, F> {
    pub fn new(
        gateway: G,
        files: F,
        keyboard_gateway: Arc<dyn salamandra_usecases::ports::KeyboardGateway + Send + Sync>,
    ) -> Self {
        let settings = Settings::new(files.clone());
        let actions = settings.custom_actions().value;
        let keyboard = Keyboard::new(settings.keyboard().value, Os::current());
        Self {
            configurator: Configurator::new(gateway),
            game_light: GameLight::new(keyboard_gateway.clone(), files.clone()),
            files,
            settings,
            actions: Arc::new(RwLock::new(actions)),
            keyboard: Arc::new(Mutex::new(keyboard)),
            light: Lighting::new(keyboard_gateway.clone()),
            keys: Keys::new(keyboard_gateway),
        }
    }

    pub fn handle(&self, command: &str, args: &Value) -> Result<Value, Error> {
        let mouse = &self.configurator;
        match command {
            "connected_mice" => Ok(mouse
                .connected()?
                .into_iter()
                .map(|m| json!({ "id": m.id, "name": m.name }))
                .collect()),
            "connect" => out(mouse.connect(arg(args, "model")?)?),
            "save_profile" => out(mouse.save_profile(arg(args, "index")?, arg(args, "profile")?)?),
            "set_active_profile" => out(mouse.set_active_profile(arg(args, "index")?)?),
            "set_macro" => {
                let events: Vec<salamandra_driver_redragon::MacroEvent> = arg(args, "events")?;
                out(mouse.set_macro(arg(args, "index")?, &events)?)
            }
            "factory_defaults" => out(mouse.factory_defaults(arg(args, "index")?)?),
            "reset_all" => out(mouse.reset_all()?),
            "backup" => out(mouse.backup(&self.files, &text(args, "path")?)?),
            "restore" => out(mouse.restore(&self.files, &text(args, "path")?)?),
            "export_profile" => out(mouse.export_profile(
                &self.files,
                &text(args, "path")?,
                arg(args, "profile")?,
            )?),
            "import_profile" => out(mouse.import_profile(&self.files, &text(args, "path")?)?),
            "key_names" => out(salamandra_driver_redragon::keys::all()),
            "macro_names" => out(self.settings.macro_names()),
            "set_macro_names" => {
                let names: Vec<String> = arg(args, "names")?;
                out(self.settings.set_macro_names(&names)?)
            }
            "custom_actions" => {
                let loaded = self.settings.custom_actions();
                Ok(json!({ "actions": loaded.value, "load_error": loaded.load_error }))
            }
            "set_custom_actions" => {
                let actions: CustomActions = arg(args, "actions")?;
                self.settings.set_custom_actions(&actions)?;
                *self.actions.write().map_err(poisoned)? = actions;
                Ok(Value::Null)
            }
            "keyboard_config" => {
                let loaded = self.settings.keyboard();
                Ok(json!({ "config": loaded.value, "load_error": loaded.load_error }))
            }
            "set_keyboard_config" => {
                let config: KeyboardConfig = arg(args, "config")?;
                self.settings.set_keyboard(&config)?;
                self.keyboard.lock().map_err(poisoned)?.replace(config);
                Ok(Value::Null)
            }
            "key_sources" => out(salamandra_hid::key_sources()?
                .into_iter()
                .map(|d| json!({ "vendor": d.vendor, "product": d.product, "name": d.name }))
                .collect::<Vec<_>>()),
            "keyboard_light" => out(self.light.state()?),
            "set_keyboard_light" => out(self.light.apply(
                arg(args, "pattern")?,
                arg(args, "speed")?,
                arg(args, "brightness")?,
                arg(args, "color")?,
            )?),
            "keyboard_model" => out(if self.keys.connected() {
                salamandra_drivers::registry()
                    .models()
                    .find(|m| m.kind.as_str() == "keyboard")
                    .map(|m| m.model)
            } else {
                None
            }),
            "keyboard_connected" => out(self.keys.connected()),
            "keyboard_keys" => out(self.keys.state()?),
            "device_layout" => {
                let id: String = arg(args, "id")?;
                let json = salamandra_drivers::layout(&id)
                    .ok_or_else(|| Error::Invalid(format!("layout desconhecido: {id}")))?;
                serde_json::from_str(json).map_err(|e| Error::Invalid(e.to_string()))
            }
            "keyboard_game_light" => out(self.game_light.state()?),
            "set_keyboard_game_key" => out(self.game_light.set_key(
                arg(args, "group")?,
                arg(args, "led")?,
                arg::<String>(args, "color")?.as_str(),
            )?),
            "fill_keyboard_game_group" => out(self
                .game_light
                .fill(arg(args, "group")?, arg::<String>(args, "color")?.as_str())?),
            "keyboard_macros" => out(self.keys.macros()?),
            "set_keyboard_macro" => out(self.keys.set_macro(
                arg(args, "slot")?,
                arg(args, "repeat")?,
                arg(args, "steps")?,
            )?),
            "assign_keyboard_macro" => out(self.keys.assign_macro(
                arg(args, "index")?,
                arg(args, "slot")?,
                arg::<String>(args, "mode")?.as_str(),
            )?),
            "set_keyboard_key" => out(self.keys.set(
                arg(args, "index")?,
                arg(args, "usage")?,
                arg(args, "media")?,
            )?),
            "autostart_enabled" => out(crate::autostart::is_enabled()),
            "set_autostart" => {
                crate::autostart::set_enabled(arg(args, "enabled")?)?;
                Ok(Value::Null)
            }
            "permissions" => out(crate::permissions::checklist(
                Os::current(),
                &crate::permissions::Probe::detect(),
            )),
            "open_permission_settings" => {
                crate::permissions::open_settings(&text(args, "id")?)?;
                Ok(Value::Null)
            }
            "installed_apps" => out(crate::infra::installed_apps()),
            "app_version" => out(env!("CARGO_PKG_VERSION")),
            other => Err(Error::Invalid(format!("comando desconhecido: {other}"))),
        }
    }
}

fn arg<T: DeserializeOwned>(args: &Value, name: &str) -> Result<T, Error> {
    serde_json::from_value(args.get(name).cloned().unwrap_or(Value::Null))
        .map_err(|e| Error::Invalid(format!("argumento {name}: {e}")))
}

fn text(args: &Value, name: &str) -> Result<String, Error> {
    arg(args, name)
}

fn out(value: impl Serialize) -> Result<Value, Error> {
    serde_json::to_value(value).map_err(|e| Error::Invalid(e.to_string()))
}

fn poisoned<T>(e: std::sync::PoisonError<T>) -> Error {
    Error::Io(e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::{DiskFiles, HidGateway};

    /// Cada pedido que as telas fazem precisa ter quem responda.
    #[test]
    fn every_command_of_the_screens_is_handled() {
        let screens = concat!(
            include_str!("../../src/lib/api.ts"),
            include_str!("../../src/lib/bridge.ts")
        );
        let source = concat!(
            include_str!("commands.rs"),
            include_str!("dialogs.rs"),
            include_str!("main.rs")
        );
        let commands: Vec<&str> = screens
            .split("invoke<")
            .skip(1)
            .filter_map(|rest| rest.split_once(">(\"")?.1.split('"').next())
            .collect();
        assert!(commands.len() >= 20, "{commands:?}");
        for command in commands {
            assert!(source.contains(&format!("\"{command}\"")), "{command}");
        }
    }

    #[test]
    fn an_unknown_command_is_refused() {
        let backend = Backend::new(
            HidGateway,
            DiskFiles::new(),
            Arc::new(crate::infra::HidKeyboard::default()),
        );
        assert!(backend.handle("formatar", &Value::Null).is_err());
    }
}
