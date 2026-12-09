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
    fn model_ids_are_unique_across_drivers() {
        let r = registry();
        let mut ids: Vec<&str> = r.models().map(|m| m.model).collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n, "dois drivers declaram o mesmo modelo");
    }
}
