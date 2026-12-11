//! Implementações das interfaces dos casos de uso.

use std::path::PathBuf;

use salamandra_driver_redragon::{DeviceSpec, Error, Mouse};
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

/// Teclado K500-B94 pelo HID: abre a cada pedido, assim ligar ou tirar o teclado não quebra nada.
#[derive(Default)]
pub struct HidKeyboard {
    /// Um pedido por vez: dois abrindo o HID ao mesmo tempo se atrapalham.
    busy: std::sync::Mutex<()>,
}

impl salamandra_usecases::ports::KeyboardGateway for HidKeyboard {
    fn read_profile(&self) -> Result<Vec<u8>, Error> {
        let _turn = self.busy.lock().unwrap_or_else(|e| e.into_inner());
        let mut keyboard =
            salamandra_driver_k500::Keyboard::new(salamandra_hid::K500Transport::open()?);
        keyboard.read_profile(salamandra_driver_k500::page::PROFILE)
    }

    fn update_profile(
        &self,
        change: salamandra_usecases::ports::ProfileChange,
    ) -> Result<(), Error> {
        let _turn = self.busy.lock().unwrap_or_else(|e| e.into_inner());
        let mut keyboard =
            salamandra_driver_k500::Keyboard::new(salamandra_hid::K500Transport::open()?);
        keyboard.update_profile(change).map(|_| ())
    }

    fn connected(&self) -> bool {
        match salamandra_hid::k500_interfaces() {
            Ok(lines) => !lines.is_empty(),
            Err(e) => {
                eprintln!("k500: não deu para listar as interfaces USB: {e}");
                false
            }
        }
    }

    fn read_keys(&self) -> Result<Vec<u8>, Error> {
        let _turn = self.busy.lock().unwrap_or_else(|e| e.into_inner());
        let mut keyboard =
            salamandra_driver_k500::Keyboard::new(salamandra_hid::K500Transport::open()?);
        keyboard.read_keys(salamandra_driver_k500::page::KEYS)
    }

    fn update_keys(&self, change: salamandra_usecases::ports::ProfileChange) -> Result<(), Error> {
        let _turn = self.busy.lock().unwrap_or_else(|e| e.into_inner());
        let mut keyboard =
            salamandra_driver_k500::Keyboard::new(salamandra_hid::K500Transport::open()?);
        keyboard.update_keys(change).map(|_| ())
    }

    fn read_macro_pages(&self) -> Result<Vec<Vec<u8>>, Error> {
        let _turn = self.busy.lock().unwrap_or_else(|e| e.into_inner());
        let mut keyboard =
            salamandra_driver_k500::Keyboard::new(salamandra_hid::K500Transport::open()?);
        salamandra_driver_k500::page::MACROS
            .iter()
            .map(|page| keyboard.read_macro_page(*page))
            .collect()
    }

    fn set_game_light(&self, groups: &[Vec<[u8; 3]>]) -> Result<(), Error> {
        let _turn = self.busy.lock().unwrap_or_else(|e| e.into_inner());
        let mut keyboard =
            salamandra_driver_k500::Keyboard::new(salamandra_hid::K500Transport::open()?);
        keyboard.set_game_light(groups)
    }

    fn set_macro(
        &self,
        buffer: usize,
        macro_: &salamandra_driver_k500::macros::Macro,
    ) -> Result<(), Error> {
        let _turn = self.busy.lock().unwrap_or_else(|e| e.into_inner());
        let mut keyboard =
            salamandra_driver_k500::Keyboard::new(salamandra_hid::K500Transport::open()?);
        keyboard.set_macro(buffer, macro_).map(|_| ())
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
    base.join(APP_ID)
}

/// Identificador do app, o domínio do dono na ordem inversa.
const APP_ID: &str = "dev.polotto.salamandra";
/// Nome da pasta de configuração antes da troca de domínio.
const OLD_APP_ID: &str = "com.polotto.salamandra";

/// Leva a configuração da pasta com o domínio antigo para a nova, uma única vez.
/// Não mexe em nada se a nova já existe ou se a antiga não existe.
pub fn migrate_config_dir() {
    let new = config_dir();
    let old = new.with_file_name(OLD_APP_ID);
    if let Err(e) = migrate(&old, &new) {
        eprintln!("configuração: não consegui trazer a pasta antiga: {e}");
    }
}

fn migrate(old: &std::path::Path, new: &std::path::Path) -> std::io::Result<()> {
    if new.exists() || !old.is_dir() {
        return Ok(());
    }
    std::fs::rename(old, new)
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
    fn migration_moves_the_old_folder_once_and_never_overwrites() {
        let root = std::env::temp_dir().join(format!("salamandra-migrate-{}", std::process::id()));
        let (old, new) = (root.join("old"), root.join("new"));
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("keyboard.json"), "antigo").unwrap();
        migrate(&old, &new).unwrap();
        assert_eq!(
            std::fs::read_to_string(new.join("keyboard.json")).unwrap(),
            "antigo"
        );
        assert!(!old.exists());
        // Com a nova já criada, uma pasta antiga que reapareça não a sobrescreve.
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("keyboard.json"), "outro").unwrap();
        migrate(&old, &new).unwrap();
        assert_eq!(
            std::fs::read_to_string(new.join("keyboard.json")).unwrap(),
            "antigo"
        );
        // Sem pasta antiga, não faz nada.
        std::fs::remove_dir_all(&old).unwrap();
        std::fs::remove_dir_all(&new).unwrap();
        migrate(&old, &new).unwrap();
        assert!(!new.exists());
        std::fs::remove_dir_all(root).ok();
    }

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
