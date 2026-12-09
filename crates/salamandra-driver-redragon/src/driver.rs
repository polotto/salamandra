//! Liga os mouses Redragon ao contrato `salamandra-device`.

use std::sync::OnceLock;

use salamandra_device::{Capability, DeviceInfo, Driver, HidInterface, Kind, Maturity};

use crate::spec::{Status, MODELS};
use crate::USAGE_PAGE;

const CAPABILITIES: &[Capability] = &[
    Capability::Profiles,
    Capability::Dpi,
    Capability::PollingRate,
    Capability::ButtonRemap,
    Capability::Macros,
    Capability::Led,
];

pub struct Redragon;

/// Instância usada para registrar o driver.
pub static DRIVER: Redragon = Redragon;

fn infos() -> &'static [DeviceInfo] {
    static INFOS: OnceLock<Vec<DeviceInfo>> = OnceLock::new();
    INFOS.get_or_init(|| {
        MODELS
            .iter()
            .map(|m| DeviceInfo {
                driver: "redragon",
                model: m.id,
                name: m.name,
                kind: Kind::Mouse,
                vendor_id: m.vendor_id,
                product_id: m.product_id,
                capabilities: CAPABILITIES,
                maturity: match m.status {
                    Status::Tested => Maturity::Tested,
                    Status::Untested => Maturity::Untested,
                },
            })
            .collect()
    })
}

impl Driver for Redragon {
    fn id(&self) -> &'static str {
        "redragon"
    }

    fn models(&self) -> &'static [DeviceInfo] {
        infos()
    }

    fn probe(&self, i: &HidInterface) -> Option<&'static DeviceInfo> {
        if i.usage_page != USAGE_PAGE {
            return None;
        }
        infos()
            .iter()
            .find(|m| m.vendor_id == i.vendor_id && m.product_id == i.product_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn iface(page: u16, product: u16) -> HidInterface {
        HidInterface {
            vendor_id: 0x04D9,
            product_id: product,
            usage_page: page,
            usage: 1,
        }
    }

    #[test]
    fn lists_every_spec_model() {
        assert_eq!(DRIVER.models().len(), MODELS.len());
    }

    #[test]
    fn recognises_only_the_config_interface() {
        assert_eq!(
            DRIVER.probe(&iface(USAGE_PAGE, 0xFC40)).map(|m| m.model),
            Some("m901-1")
        );
        assert!(DRIVER.probe(&iface(0x0001, 0xFC40)).is_none());
        assert!(DRIVER.probe(&iface(USAGE_PAGE, 0x0001)).is_none());
    }
}
