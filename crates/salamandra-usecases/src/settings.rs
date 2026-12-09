//! Configurações que ficam só no computador.

use salamandra_driver_redragon::custom::CustomActions;
use salamandra_driver_redragon::events::Os;
use salamandra_driver_redragon::keyboard::KeyboardConfig;
use salamandra_driver_redragon::{map, Error};
use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::ports::Files;

const MACRO_NAMES: &str = "macro-names.json";
const CUSTOM_ACTIONS: &str = "custom-actions.json";
const KEYBOARD: &str = "keyboard.json";

/// Conteúdo e, se o arquivo estiver ruim, o motivo: a tela abre vazia e deixa regravar.
pub struct Loaded<T> {
    pub value: T,
    pub load_error: Option<String>,
}

pub struct Settings<F: Files> {
    files: F,
}

impl<F: Files> Settings<F> {
    pub fn new(files: F) -> Self {
        Self { files }
    }

    pub fn macro_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .load(MACRO_NAMES, |_: &Vec<String>| Ok(()))
            .value
            .unwrap_or_default();
        names.resize(map::MACRO_COUNT, String::new());
        names
    }

    pub fn set_macro_names(&self, names: &[String]) -> Result<(), Error> {
        self.save(MACRO_NAMES, &names)
    }

    pub fn custom_actions(&self) -> Loaded<CustomActions> {
        let loaded = self.load(CUSTOM_ACTIONS, |a: &CustomActions| {
            a.validate(Os::current())
        });
        Loaded {
            value: loaded.value.unwrap_or_default(),
            load_error: loaded.load_error,
        }
    }

    pub fn set_custom_actions(&self, actions: &CustomActions) -> Result<(), Error> {
        actions.validate(Os::current())?;
        self.save(CUSTOM_ACTIONS, actions)
    }

    pub fn keyboard(&self) -> Loaded<KeyboardConfig> {
        let loaded = self.load(KEYBOARD, |k: &KeyboardConfig| k.validate(Os::current()));
        Loaded {
            value: loaded.value.unwrap_or_default(),
            load_error: loaded.load_error,
        }
    }

    pub fn set_keyboard(&self, config: &KeyboardConfig) -> Result<(), Error> {
        config.validate(Os::current())?;
        self.save(KEYBOARD, config)
    }

    fn load<T: DeserializeOwned>(
        &self,
        name: &str,
        check: impl Fn(&T) -> Result<(), Error>,
    ) -> Loaded<Option<T>> {
        let path = self.files.config_path(name);
        let result = self.files.read(&path).and_then(|text| {
            text.map(|t| {
                let value: T =
                    serde_json::from_str(&t).map_err(|e| Error::Invalid(format!("{path}: {e}")))?;
                check(&value)?;
                Ok(value)
            })
            .transpose()
        });
        match result {
            Ok(value) => Loaded {
                value,
                load_error: None,
            },
            Err(e) => Loaded {
                value: None,
                load_error: Some(e.to_string()),
            },
        }
    }

    fn save<T: Serialize + ?Sized>(&self, name: &str, value: &T) -> Result<(), Error> {
        let json =
            serde_json::to_string_pretty(value).map_err(|e| Error::Invalid(e.to_string()))?;
        self.files.write(&self.files.config_path(name), &json)
    }
}
