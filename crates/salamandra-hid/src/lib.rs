//! Transporte USB HID por `hidapi`: Windows (`HidD_SetFeature`), Linux
//! (`hidraw`) e macOS (IOKit, aberto sem exclusividade).

use hidapi::{HidApi, HidDevice};
use salamandra_device::{DeviceInfo, HidInterface, Registry};
use salamandra_driver_redragon::spec::{self, DeviceSpec, MODELS};
use salamandra_driver_redragon::{Error, Mouse, Transport, USAGE_PAGE};

pub struct HidTransport {
    device: HidDevice,
    release: u16,
}

impl HidTransport {
    /// Abre o primeiro mouse suportado conectado.
    pub fn open() -> Result<Self, Error> {
        Ok(Self::open_model(None)?.0)
    }

    /// Abre a interface de configuração (usage page `0xFFA0`) de um mouse da
    /// tabela de modelos. Com mais de um conectado, `prefer` (id do modelo)
    /// escolhe qual; sem ele, o erro lista os encontrados.
    pub fn open_model(prefer: Option<&str>) -> Result<(Self, &'static DeviceSpec), Error> {
        let api = HidApi::new().map_err(io)?;
        let found = enumerate(&api);
        let (model, info) =
            match (prefer, found.as_slice()) {
                (_, []) => return Err(Error::NotFound),
                (Some(id), list) => *list
                    .iter()
                    .find(|(m, _)| m.id.eq_ignore_ascii_case(id))
                    .ok_or_else(|| {
                        Error::Invalid(format!(
                            "modelo {id} não está conectado. Conectados: {}",
                            list.iter()
                                .map(|(m, _)| m.id)
                                .collect::<Vec<_>>()
                                .join(", ")
                        ))
                    })?,
                (None, [only]) => *only,
                (None, list) => {
                    return Err(Error::Invalid(format!(
                    "mais de um mouse conectado ({}). Escolha com --model <id> ou SALAMANDRA_MODEL",
                    list.iter().map(|(m, _)| m.id).collect::<Vec<_>>().join(", ")
                )))
                }
            };
        let device = info.open_device(&api).map_err(|e| {
            Error::Io(format!(
                "não deu para abrir o mouse ({e}).{}",
                if cfg!(target_os = "linux") {
                    " No Linux, instale a regra udev do projeto."
                } else {
                    ""
                }
            ))
        })?;
        Ok((
            Self {
                device,
                release: info.release_number(),
            },
            model,
        ))
    }

    /// Espera até `timeout_ms` por um report de entrada da interface de
    /// configuração (eventos do mouse e atalhos). `None` se nada chegou.
    pub fn read_event(&self, timeout_ms: i32) -> Result<Option<Vec<u8>>, Error> {
        let mut buf = [0u8; 64];
        let n = self.device.read_timeout(&mut buf, timeout_ms).map_err(io)?;
        Ok((n > 0).then(|| buf[..n].to_vec()))
    }
}

impl Transport for HidTransport {
    fn release(&self) -> Option<u16> {
        Some(self.release)
    }

    fn set_feature(&mut self, report: &[u8]) -> Result<(), Error> {
        self.device.send_feature_report(report).map_err(io)
    }

    fn get_feature(&mut self, report_id: u8, size: usize) -> Result<Vec<u8>, Error> {
        let mut buf = vec![0u8; size];
        buf[0] = report_id;
        let n = self.device.get_feature_report(&mut buf).map_err(io)?;
        buf.truncate(n);
        Ok(buf)
    }
}

pub fn open() -> Result<Mouse<HidTransport>, Error> {
    open_model(std::env::var("SALAMANDRA_MODEL").ok().as_deref())
}

pub fn open_model(prefer: Option<&str>) -> Result<Mouse<HidTransport>, Error> {
    let (transport, model) = HidTransport::open_model(prefer)?;
    Ok(Mouse::with_spec(transport, model))
}

/// Mouses suportados conectados, um por modelo, na ordem em que o sistema os lista.
fn enumerate(api: &HidApi) -> Vec<(&'static DeviceSpec, &hidapi::DeviceInfo)> {
    let mut found: Vec<(&'static DeviceSpec, &hidapi::DeviceInfo)> = Vec::new();
    for info in api.device_list() {
        if info.usage_page() != USAGE_PAGE {
            continue;
        }
        if let Some(model) = spec::by_product_id(info.vendor_id(), info.product_id()) {
            if !found.iter().any(|(m, _)| m.id == model.id) {
                found.push((model, info));
            }
        }
    }
    found
}

/// Dispositivo que pode mandar teclas para o computador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeySource {
    pub vendor: u16,
    pub product: u16,
    pub name: String,
}

/// Dispositivos conectados que se apresentam como teclado (o mouse com teclas
/// de macro entra), um por par fornecedor e produto. Só enumera; não abre nada.
pub fn key_sources() -> Result<Vec<KeySource>, Error> {
    let api = HidApi::new().map_err(io)?;
    let mut found: Vec<KeySource> = Vec::new();
    for info in api.device_list() {
        // Teclado: página Genérico (0x01), uso 6.
        if info.usage_page() != 0x01 || info.usage() != 0x06 {
            continue;
        }
        let (vendor, product) = (info.vendor_id(), info.product_id());
        if found
            .iter()
            .any(|d| d.vendor == vendor && d.product == product)
        {
            continue;
        }
        let name = info
            .product_string()
            .filter(|n| !n.trim().is_empty())
            .map_or_else(|| format!("{vendor:04x}:{product:04x}"), str::to_string);
        found.push(KeySource {
            vendor,
            product,
            name,
        });
    }
    found.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(found)
}

/// Modelos suportados que estão conectados agora.
pub fn connected_models() -> Result<Vec<&'static DeviceSpec>, Error> {
    let api = HidApi::new().map_err(io)?;
    Ok(enumerate(&api).into_iter().map(|(m, _)| m).collect())
}

/// Qual modelo abrir quando o app pode ter mais de um mouse: o escolhido, se
/// ainda estiver conectado; senão `SALAMANDRA_MODEL`, se conectado; senão o primeiro, se
/// houver mais de um. `None` deixa a escolha para `open` (um mouse só).
pub fn pick_model(preferred: Option<&str>) -> Option<String> {
    let connected: Vec<&str> = connected_models()
        .map(|list| list.into_iter().map(|m| m.id).collect())
        .unwrap_or_default();
    choose_model(
        &connected,
        preferred,
        std::env::var("SALAMANDRA_MODEL").ok().as_deref(),
    )
}

fn choose_model(connected: &[&str], preferred: Option<&str>, env: Option<&str>) -> Option<String> {
    if let Some(p) = preferred.filter(|p| connected.iter().any(|c| c.eq_ignore_ascii_case(p))) {
        return Some(p.to_string());
    }
    if let Some(e) = env.filter(|e| connected.iter().any(|c| c.eq_ignore_ascii_case(e))) {
        return Some(e.to_string());
    }
    (connected.len() > 1).then(|| connected[0].to_string())
}

/// Dispositivos de qualquer driver do `registry` que estão conectados agora, um por
/// modelo. Só enumera; não abre nada.
pub fn connected_devices(registry: &Registry) -> Result<Vec<&'static DeviceInfo>, Error> {
    let api = HidApi::new().map_err(io)?;
    let mut found: Vec<&'static DeviceInfo> = Vec::new();
    for info in api.device_list() {
        let interface = HidInterface {
            vendor_id: info.vendor_id(),
            product_id: info.product_id(),
            usage_page: info.usage_page(),
            usage: info.usage(),
        };
        if let Some(model) = registry.probe(&interface) {
            if !found.iter().any(|m| m.model == model.model) {
                found.push(model);
            }
        }
    }
    Ok(found)
}

/// Transporte do teclado K500-B94. Cada Feature Report vai para o dispositivo HID cujo
/// descritor o declara: no Windows são handles separados, no macOS um só atende todos.
pub struct K500Transport {
    devices: Vec<(HidDevice, Vec<(u8, usize)>)>,
}

impl K500Transport {
    pub fn open() -> Result<Self, Error> {
        use salamandra_driver_k500::{
            feature_reports, PRODUCT_ID, REPORT_COMMAND, REPORT_DATA, USAGE_PAGE, VENDOR_ID,
        };
        let api = HidApi::new().map_err(io)?;
        let mut devices: Vec<(HidDevice, Vec<(u8, usize)>)> = Vec::new();
        let mut last_error: Option<String> = None;
        let mut seen = false;
        for info in api.device_list() {
            if info.vendor_id() != VENDOR_ID
                || info.product_id() != PRODUCT_ID
                || info.usage_page() != USAGE_PAGE
            {
                continue;
            }
            seen = true;
            let device = match info.open_device(&api) {
                Ok(d) => d,
                Err(e) => {
                    last_error = Some(format!("abrir: {e}"));
                    continue;
                }
            };
            let mut descriptor = [0u8; 4096];
            let n = match device.get_report_descriptor(&mut descriptor) {
                Ok(n) => n,
                Err(e) => {
                    last_error = Some(format!("descritor: {e}"));
                    continue;
                }
            };
            devices.push((device, feature_reports(&descriptor[..n])));
        }
        let has = |id: u8| {
            devices
                .iter()
                .any(|(_, reports)| reports.iter().any(|(r, _)| *r == id))
        };
        if has(REPORT_COMMAND) && has(REPORT_DATA) {
            return Ok(Self { devices });
        }
        if !seen && last_error.is_none() {
            return Err(Error::NotFound);
        }
        Err(Error::Io(format!(
            "o teclado foi achado, mas não os reports de configuração (5 e 6){}{}",
            last_error.map_or(String::new(), |e| format!(" ({e})")),
            if cfg!(target_os = "linux") {
                ". No Linux, instale a regra udev do projeto."
            } else {
                ""
            }
        )))
    }

    /// Dispositivo que declara o report, com o tamanho declarado (contando o ID).
    fn device(&self, report_id: u8) -> Result<(&HidDevice, usize), Error> {
        self.devices
            .iter()
            .find_map(|(d, reports)| {
                reports
                    .iter()
                    .find(|(r, _)| *r == report_id)
                    .map(|(_, len)| (d, *len))
            })
            .ok_or_else(|| Error::Invalid(format!("report {report_id} não existe no teclado")))
    }
}

impl Transport for K500Transport {
    fn set_feature(&mut self, report: &[u8]) -> Result<(), Error> {
        let id = *report
            .first()
            .ok_or_else(|| Error::Invalid("report vazio".into()))?;
        let (device, declared) = self.device(id)?;
        device
            .send_feature_report(salamandra_driver_k500::fit_report(report, declared)?)
            .map_err(io)
    }

    fn get_feature(&mut self, report_id: u8, size: usize) -> Result<Vec<u8>, Error> {
        // O macOS só aceita o tamanho que o descritor declara; pedir mais dá erro.
        let (device, declared) = self.device(report_id)?;
        let mut buf = vec![0u8; size.min(declared)];
        buf[0] = report_id;
        let n = device.get_feature_report(&mut buf).map_err(io)?;
        buf.truncate(n);
        Ok(buf)
    }
}

/// Diagnóstico: cada interface HID do teclado (qualquer usage page), com o maior
/// Feature Report do descritor e o descritor em hexadecimal. Só lê.
pub fn k500_interfaces() -> Result<Vec<String>, Error> {
    use salamandra_driver_k500::{feature_reports, PRODUCT_ID, VENDOR_ID};
    let api = HidApi::new().map_err(io)?;
    let mut lines = Vec::new();
    for info in api.device_list() {
        if info.vendor_id() != VENDOR_ID || info.product_id() != PRODUCT_ID {
            continue;
        }
        let head = format!(
            "interface {} página {:04x} uso {:04x}",
            info.interface_number(),
            info.usage_page(),
            info.usage()
        );
        let detail = match info.open_device(&api) {
            Err(e) => format!("não abriu: {e}"),
            Ok(device) => {
                let mut d = [0u8; 4096];
                match device.get_report_descriptor(&mut d) {
                    Err(e) => format!("sem descritor: {e}"),
                    Ok(n) => format!(
                        "features (id, bytes) {:?}; descritor ({n} bytes): {}",
                        feature_reports(&d[..n]),
                        d[..n]
                            .iter()
                            .map(|b| format!("{b:02x}"))
                            .collect::<Vec<_>>()
                            .join("")
                    ),
                }
            }
        };
        lines.push(format!("{head}: {detail}"));
    }
    Ok(lines)
}

/// Diagnóstico: em cada dispositivo HID do teclado, tenta ler cada Feature Report
/// declarado (antes e depois da consulta de assinatura, a mesma do oficial) e conta o
/// que veio ou o erro. Não grava nada além dessa consulta.
pub fn k500_probe() -> Result<Vec<String>, Error> {
    use salamandra_driver_k500::{
        feature_reports, signature_report, PRODUCT_ID, USAGE_PAGE, VENDOR_ID,
    };
    let api = HidApi::new().map_err(io)?;
    let mut lines = Vec::new();
    let get = |device: &HidDevice, id: u8, len: usize| -> String {
        let mut buf = vec![0u8; len];
        buf[0] = id;
        match device.get_feature_report(&mut buf) {
            Ok(n) => format!(
                "ok {n} bytes: {}",
                buf[..n.min(16)]
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            ),
            Err(e) => format!("erro {e}"),
        }
    };
    for info in api.device_list() {
        if info.vendor_id() != VENDOR_ID || info.product_id() != PRODUCT_ID {
            continue;
        }
        let head = format!("página {:04x} uso {:04x}", info.usage_page(), info.usage());
        let device = match info.open_device(&api) {
            Ok(d) => d,
            Err(e) => {
                lines.push(format!("{head}: não abriu: {e}"));
                continue;
            }
        };
        let mut d = [0u8; 4096];
        let reports = device
            .get_report_descriptor(&mut d)
            .map(|n| feature_reports(&d[..n]))
            .unwrap_or_default();
        for (id, len) in reports {
            lines.push(format!(
                "{head} report {id} antes: {}",
                get(&device, id, len)
            ));
        }
        if info.usage_page() == USAGE_PAGE {
            let sent = device.send_feature_report(&signature_report()[..6]);
            lines.push(format!("{head} envia 05 81: {sent:?}"));
            std::thread::sleep(std::time::Duration::from_millis(20));
            for (id, len) in [(5u8, 6usize), (5, 7), (5, 9), (6, 0x408)] {
                lines.push(format!(
                    "{head} report {id} depois ({len}): {}",
                    get(&device, id, len)
                ));
            }
        }
    }
    Ok(lines)
}

/// Modelos que o Salamandra conhece, para listar na interface.
pub fn known_models() -> &'static [DeviceSpec] {
    MODELS
}

fn io(e: hidapi::HidError) -> Error {
    Error::Io(e.to_string())
}

#[cfg(test)]
mod tests {
    use super::choose_model;

    #[test]
    fn keeps_the_choice_while_it_is_connected() {
        let two = ["m901-1", "m711-cobra"];
        assert_eq!(
            choose_model(&two, Some("m711-cobra"), None).as_deref(),
            Some("m711-cobra")
        );
    }

    #[test]
    fn drops_a_choice_that_was_unplugged() {
        let two = ["m901-1", "m711-cobra"];
        assert_eq!(
            choose_model(&two, Some("m908-impact"), None).as_deref(),
            Some("m901-1")
        );
        assert_eq!(choose_model(&["m901-1"], Some("m908-impact"), None), None);
    }

    #[test]
    fn the_environment_wins_over_the_first_mouse_but_not_over_a_choice() {
        let two = ["m901-1", "m711-cobra"];
        assert_eq!(
            choose_model(&two, None, Some("m711-cobra")).as_deref(),
            Some("m711-cobra")
        );
        assert_eq!(
            choose_model(&two, Some("m901-1"), Some("m711-cobra")).as_deref(),
            Some("m901-1")
        );
    }

    #[test]
    fn an_environment_choice_that_is_unplugged_is_ignored() {
        let two = ["m901-1", "m711-cobra"];
        assert_eq!(
            choose_model(&two, None, Some("m908-impact")).as_deref(),
            Some("m901-1")
        );
    }

    #[test]
    fn one_mouse_needs_no_choice() {
        assert_eq!(choose_model(&["m901-1"], None, None), None);
        assert_eq!(choose_model(&[], None, None), None);
    }
}
