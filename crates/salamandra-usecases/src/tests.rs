use std::cell::RefCell;
use std::collections::BTreeMap;

use salamandra_driver_redragon::defaults::factory_profile;
use salamandra_driver_redragon::fake::MemoryTransport;
use salamandra_driver_redragon::keyboard::KeyboardConfig;
use salamandra_driver_redragon::{spec, ButtonAction, DeviceSpec, Error, Mouse};

use crate::ports::{Files, MouseGateway};
use crate::{Configurator, Settings};

#[derive(Default)]
struct FakeFiles(RefCell<BTreeMap<String, String>>);

impl Files for FakeFiles {
    fn read(&self, path: &str) -> Result<Option<String>, Error> {
        Ok(self.0.borrow().get(path).cloned())
    }

    fn write(&self, path: &str, text: &str) -> Result<(), Error> {
        self.0.borrow_mut().insert(path.into(), text.into());
        Ok(())
    }

    fn config_path(&self, name: &str) -> String {
        name.into()
    }
}

struct FakeGateway(Vec<&'static DeviceSpec>);

impl MouseGateway for FakeGateway {
    type Link = MemoryTransport;

    fn connected(&self) -> Result<Vec<&'static DeviceSpec>, Error> {
        Ok(self.0.clone())
    }

    fn pick(&self, preferred: Option<&str>) -> Option<String> {
        preferred.map(String::from)
    }

    fn open(&self, _: Option<&str>) -> Result<Mouse<MemoryTransport>, Error> {
        let mut mouse = Mouse::new(MemoryTransport::default());
        mouse.session_delay = std::time::Duration::ZERO;
        Ok(mouse)
    }
}

fn configurator() -> Configurator<FakeGateway> {
    Configurator::new(FakeGateway(vec![&spec::M901_1]))
}

#[test]
fn a_profile_file_round_trips_and_one_without_left_click_is_refused() {
    let (app, files) = (configurator(), FakeFiles::default());
    let profile = factory_profile(2);
    app.export_profile(&files, "p.json", profile.clone())
        .unwrap();
    assert_eq!(app.import_profile(&files, "p.json").unwrap(), profile);

    let mut broken = profile;
    broken.buttons[0] = ButtonAction::Disabled;
    app.export_profile(&files, "p.json", broken).unwrap();
    assert!(app.import_profile(&files, "p.json").is_err());
    files.write("p.json", "{\"format\":\"outro\"}").unwrap();
    assert!(app.import_profile(&files, "p.json").is_err());
}

#[test]
fn choosing_a_mouse_that_is_not_plugged_keeps_the_current_one() {
    let app = configurator();
    assert!(app.connect(Some("m711-cobra".into())).is_err());
    assert_eq!(app.preferred(), None);
}

#[test]
fn saving_needs_a_loaded_profile() {
    assert!(configurator().save_profile(0, factory_profile(0)).is_err());
}

#[test]
fn a_bad_settings_file_loads_empty_with_the_reason() {
    let files = FakeFiles::default();
    files.write("keyboard.json", "não é json").unwrap();
    let loaded = Settings::new(files).keyboard();
    assert_eq!(loaded.value, KeyboardConfig::default());
    assert!(loaded.load_error.is_some());
}

#[test]
fn missing_files_are_not_errors() {
    let settings = Settings::new(FakeFiles::default());
    assert!(settings.keyboard().load_error.is_none());
    assert!(settings.custom_actions().load_error.is_none());
    assert_eq!(
        settings.macro_names().len(),
        salamandra_driver_redragon::map::MACRO_COUNT
    );
}
