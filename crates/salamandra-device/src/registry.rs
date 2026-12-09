use crate::{DeviceInfo, Driver, HidInterface};

/// Drivers ativos no programa. Quem monta o programa escolhe a lista.
pub struct Registry {
    drivers: Vec<&'static dyn Driver>,
}

/// Nenhum driver registrado tem esse identificador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownDriver(pub String);

impl Registry {
    pub fn new(drivers: Vec<&'static dyn Driver>) -> Self {
        Self { drivers }
    }

    pub fn drivers(&self) -> &[&'static dyn Driver] {
        &self.drivers
    }

    pub fn driver(&self, id: &str) -> Result<&'static dyn Driver, UnknownDriver> {
        self.drivers
            .iter()
            .copied()
            .find(|d| d.id() == id)
            .ok_or_else(|| UnknownDriver(id.to_string()))
    }

    /// Todos os modelos de todos os drivers.
    pub fn models(&self) -> impl Iterator<Item = &'static DeviceInfo> + '_ {
        self.drivers.iter().flat_map(|d| d.models().iter())
    }

    pub fn model(&self, id: &str) -> Option<&'static DeviceInfo> {
        self.models().find(|m| m.model.eq_ignore_ascii_case(id))
    }

    /// Primeiro driver que reconhece a interface.
    pub fn probe(&self, interface: &HidInterface) -> Option<&'static DeviceInfo> {
        self.drivers.iter().find_map(|d| d.probe(interface))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Capability, Kind, Maturity};

    struct One;
    static INFO: DeviceInfo = DeviceInfo {
        driver: "one",
        model: "m1",
        name: "Um",
        kind: Kind::Mouse,
        vendor_id: 1,
        product_id: 2,
        capabilities: &[Capability::Dpi],
        maturity: Maturity::Tested,
    };
    impl Driver for One {
        fn id(&self) -> &'static str {
            "one"
        }
        fn models(&self) -> &'static [DeviceInfo] {
            std::slice::from_ref(&INFO)
        }
        fn probe(&self, i: &HidInterface) -> Option<&'static DeviceInfo> {
            (i.vendor_id == 1 && i.product_id == 2).then_some(&INFO)
        }
    }
    static ONE: One = One;

    fn iface(v: u16, p: u16) -> HidInterface {
        HidInterface {
            vendor_id: v,
            product_id: p,
            usage_page: 0,
            usage: 0,
        }
    }

    #[test]
    fn finds_models_and_drivers() {
        let r = Registry::new(vec![&ONE]);
        assert_eq!(r.model("M1").map(|m| m.name), Some("Um"));
        assert!(r.driver("one").is_ok());
        assert_eq!(r.driver("x").err(), Some(UnknownDriver("x".into())));
    }

    #[test]
    fn probe_asks_every_driver() {
        let r = Registry::new(vec![&ONE]);
        assert!(r.probe(&iface(1, 2)).is_some());
        assert!(r.probe(&iface(1, 3)).is_none());
        assert!(Registry::new(vec![]).probe(&iface(1, 2)).is_none());
    }

    #[test]
    fn capabilities_are_queryable() {
        assert!(INFO.has(Capability::Dpi));
        assert!(!INFO.has(Capability::Led));
    }
}
