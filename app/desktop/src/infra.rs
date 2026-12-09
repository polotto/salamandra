//! Implementações das interfaces dos casos de uso.

use std::path::PathBuf;

use salamandra_core::{DeviceSpec, Error, Mouse};
use salamandra_hid::HidTransport;
use salamandra_usecases::ports::{Files, MouseGateway};

pub struct HidGateway;

impl MouseGateway for HidGateway {
    type Link = HidTransport;

    fn connected(&self) -> Result<Vec<&'static DeviceSpec>, Error> {
        salamandra_hid::connected_models()
    }

    fn pick(&self, preferred: Option<&str>) -> Option<String> {
        salamandra_hid::pick_model(preferred)
    }

    fn open(&self, model: Option<&str>) -> Result<Mouse<HidTransport>, Error> {
        salamandra_hid::open_model(model)
    }
}

#[derive(Clone)]
pub struct DiskFiles {
    config_dir: PathBuf,
}

impl DiskFiles {
    pub fn new() -> Self {
        Self {
            config_dir: config_dir(),
        }
    }
}

impl Files for DiskFiles {
    fn read(&self, path: &str) -> Result<Option<String>, Error> {
        match std::fs::read_to_string(path) {
            Ok(text) => Ok(Some(text)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(Error::Io(format!("{path}: {e}"))),
        }
    }

    fn write(&self, path: &str, text: &str) -> Result<(), Error> {
        let fail = |e: std::io::Error| Error::Io(format!("{path}: {e}"));
        if let Some(parent) = std::path::Path::new(path).parent() {
            std::fs::create_dir_all(parent).map_err(fail)?;
        }
        // Grava num arquivo ao lado e renomeia, para uma queda no meio não truncar a config.
        let tmp = format!("{path}.tmp");
        let mut file = std::fs::File::create(&tmp).map_err(fail)?;
        std::io::Write::write_all(&mut file, text.as_bytes()).map_err(fail)?;
        file.sync_all().map_err(fail)?;
        std::fs::rename(&tmp, path).map_err(fail)
    }

    fn config_path(&self, name: &str) -> String {
        self.config_dir.join(name).to_string_lossy().into_owned()
    }
}

/// Mesma pasta que o app usava com o Tauri, para não perder o que já foi salvo.
pub fn config_dir() -> PathBuf {
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let home = var("HOME").unwrap_or_default();
    let base = if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else if cfg!(windows) {
        var("APPDATA").unwrap_or_default()
    } else {
        var("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config"))
    };
    base.join("com.polotto.salamandra")
}

/// Apps instalados, para a tela sugerir em "Abrir app".
pub fn installed_apps() -> Vec<String> {
    if !cfg!(target_os = "macos") {
        return Vec::new();
    }
    let home = std::env::var("HOME").unwrap_or_default();
    let mut apps: Vec<String> = [
        "/Applications".to_string(),
        "/Applications/Utilities".to_string(),
        "/System/Applications".to_string(),
        format!("{home}/Applications"),
    ]
    .iter()
    .filter_map(|dir| std::fs::read_dir(dir).ok())
    .flatten()
    .flatten()
    .filter_map(|e| {
        e.file_name()
            .to_str()?
            .strip_suffix(".app")
            .map(String::from)
    })
    .collect();
    apps.sort();
    apps.dedup();
    apps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_replaces_the_file_and_leaves_no_temp_behind() {
        let dir = std::env::temp_dir().join(format!("salamandra-write-{}", std::process::id()));
        let files = DiskFiles {
            config_dir: dir.clone(),
        };
        let path = files.config_path("keyboard.json");
        files.write(&path, "um").unwrap();
        files.write(&path, "dois").unwrap();
        assert_eq!(files.read(&path).unwrap().as_deref(), Some("dois"));
        assert!(!std::path::Path::new(&format!("{path}.tmp")).exists());
        std::fs::remove_dir_all(dir).ok();
    }
}
