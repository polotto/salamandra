//! O que o usuário precisa liberar ou fazer sozinho. Só devolve ids e situação;
//! os textos (pt-BR e inglês) ficam na tela.

use salamandra_driver_redragon::events::Os;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// Conferido e liberado.
    Granted,
    /// Conferido e faltando.
    Missing,
    /// O app não consegue conferir ou só o usuário pode fazer.
    Manual,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Item {
    pub id: &'static str,
    pub status: Status,
    /// Dá para abrir os ajustes do sistema para esse item.
    pub can_open: bool,
}

/// O que o sistema respondeu agora. Separado para a lista ser testável.
pub struct Probe {
    pub accessibility: bool,
    pub input_monitoring: bool,
    pub autostart: bool,
    pub udev_rule: bool,
    pub wayland: bool,
}

impl Probe {
    pub fn detect() -> Self {
        Self {
            accessibility: accessibility(),
            input_monitoring: input_monitoring(),
            autostart: crate::autostart::is_enabled(),
            udev_rule: udev_rule(),
            wayland: std::env::var("XDG_SESSION_TYPE").is_ok_and(|t| t == "wayland"),
        }
    }
}

#[cfg(target_os = "macos")]
fn accessibility() -> bool {
    salamandra_service::keyboard_macos::trusted()
}

#[cfg(not(target_os = "macos"))]
fn accessibility() -> bool {
    true
}

#[cfg(target_os = "macos")]
fn input_monitoring() -> bool {
    salamandra_service::hid_source_macos::input_monitoring_granted()
}

#[cfg(not(target_os = "macos"))]
fn input_monitoring() -> bool {
    true
}

fn udev_rule() -> bool {
    ["/etc", "/usr/lib", "/lib"].iter().any(|dir| {
        std::path::Path::new(dir)
            .join("udev/rules.d/70-salamandra.rules")
            .exists()
    })
}

pub fn checklist(os: Os, probe: &Probe) -> Vec<Item> {
    let item = |id, status, can_open| Item {
        id,
        status,
        can_open,
    };
    let checked = |ok| if ok { Status::Granted } else { Status::Missing };
    let mut list = Vec::new();
    match os {
        Os::MacOs => {
            list.push(item("accessibility", checked(probe.accessibility), true));
            list.push(item(
                "input_monitoring",
                checked(probe.input_monitoring),
                true,
            ));
            list.push(item("first_open", Status::Manual, false));
        }
        Os::Linux => {
            list.push(item("udev_rule", checked(probe.udev_rule), false));
            list.push(item("x11_session", checked(!probe.wayland), false));
        }
        Os::Windows => list.push(item("smartscreen", Status::Manual, false)),
    }
    list.push(item(
        "autostart",
        if probe.autostart {
            Status::Granted
        } else {
            Status::Manual
        },
        false,
    ));
    list.push(item("write_to_mouse", Status::Manual, false));
    list
}

/// Abre a tela de ajustes do sistema onde o usuário libera o item.
pub fn open_settings(id: &str) -> Result<(), salamandra_driver_redragon::Error> {
    #[cfg(target_os = "macos")]
    if let Some(pane) = match id {
        "accessibility" => Some("Privacy_Accessibility"),
        "input_monitoring" => Some("Privacy_ListenEvent"),
        _ => None,
    } {
        let status = std::process::Command::new("open")
            .arg(format!(
                "x-apple.systempreferences:com.apple.preference.security?{pane}"
            ))
            .status()
            .map_err(|e| salamandra_driver_redragon::Error::Io(e.to_string()))?;
        return if status.success() {
            Ok(())
        } else {
            Err(salamandra_driver_redragon::Error::Io(
                "não deu para abrir os ajustes do sistema".into(),
            ))
        };
    }
    Err(salamandra_driver_redragon::Error::Invalid(format!(
        "sem ajustes para abrir: {id}"
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn probe() -> Probe {
        Probe {
            accessibility: false,
            input_monitoring: false,
            autostart: false,
            udev_rule: false,
            wayland: true,
        }
    }
    fn status(list: &[Item], id: &str) -> Status {
        list.iter().find(|i| i.id == id).unwrap().status
    }

    #[test]
    fn macos_asks_for_accessibility_and_reports_it() {
        let mut p = probe();
        let list = checklist(Os::MacOs, &p);
        assert_eq!(status(&list, "accessibility"), Status::Missing);
        assert!(
            list.iter()
                .find(|i| i.id == "accessibility")
                .unwrap()
                .can_open
        );
        p.accessibility = true;
        assert_eq!(
            status(&checklist(Os::MacOs, &p), "accessibility"),
            Status::Granted
        );
    }

    #[test]
    fn macos_asks_for_input_monitoring_and_other_systems_do_not() {
        let mut p = probe();
        let list = checklist(Os::MacOs, &p);
        assert_eq!(status(&list, "input_monitoring"), Status::Missing);
        assert!(
            list.iter()
                .find(|i| i.id == "input_monitoring")
                .unwrap()
                .can_open
        );
        p.input_monitoring = true;
        assert_eq!(
            status(&checklist(Os::MacOs, &p), "input_monitoring"),
            Status::Granted
        );
        assert!(checklist(Os::Linux, &p)
            .iter()
            .all(|i| i.id != "input_monitoring"));
    }

    #[test]
    fn linux_checks_the_udev_rule_and_the_x11_session() {
        let list = checklist(Os::Linux, &probe());
        assert_eq!(status(&list, "udev_rule"), Status::Missing);
        assert_eq!(status(&list, "x11_session"), Status::Missing);
        assert!(list.iter().all(|i| i.id != "accessibility"));
    }

    #[test]
    fn every_system_lists_autostart_and_writing_to_the_mouse_as_the_users_call() {
        for os in [Os::MacOs, Os::Linux, Os::Windows] {
            let list = checklist(os, &probe());
            assert_eq!(status(&list, "autostart"), Status::Manual);
            assert_eq!(status(&list, "write_to_mouse"), Status::Manual);
        }
        let mut p = probe();
        p.autostart = true;
        assert_eq!(
            status(&checklist(Os::Windows, &p), "autostart"),
            Status::Granted
        );
    }

    #[test]
    fn opening_settings_for_an_unknown_item_is_an_error() {
        assert!(open_settings("nada").is_err());
    }
}
