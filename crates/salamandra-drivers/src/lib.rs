//! Lista dos drivers compilados no programa. É o único lugar que conhece todos
//! os crates `salamandra-driver-*`: o resto do código fala só com o contrato
//! `salamandra-device`.

use salamandra_device::{Driver, Registry};

/// Drivers ligados pelas features do crate.
#[allow(unused_mut, clippy::vec_init_then_push)]
pub fn registry() -> Registry {
    let mut list: Vec<&'static dyn Driver> = Vec::new();
    #[cfg(feature = "redragon")]
    list.push(&salamandra_driver_redragon::driver::DRIVER);
    #[cfg(feature = "k500")]
    list.push(&salamandra_driver_k500::DRIVER);
    Registry::new(list)
}

/// JSON do desenho físico de um modelo (`layouts/*.json` do driver), procurado em todos os
/// drivers ligados. A tela só conhece o id; nenhum crate de driver é citado fora daqui.
#[allow(unused_variables)]
pub fn layout(id: &str) -> Option<&'static str> {
    #[cfg(feature = "k500")]
    if let Some(json) = salamandra_driver_k500::layout::find(id) {
        return Some(json);
    }
    #[cfg(feature = "redragon")]
    if let Some(json) = salamandra_driver_redragon::layout::find(id) {
        return Some(json);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_build_has_both_drivers() {
        let r = registry();
        assert!(r.driver("redragon").is_ok());
        assert!(r.driver("k500").is_ok());
    }

    #[test]
    fn finds_a_layout_through_the_drivers() {
        assert!(layout("k500-b94").is_some());
        assert!(layout("m901-1").is_some());
        assert!(layout("nada").is_none());
    }

    #[test]
    fn model_ids_are_unique_across_drivers() {
        let r = registry();
        let mut ids: Vec<&str> = r.models().map(|m| m.model).collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n, "dois drivers declaram o mesmo modelo");
    }
}
