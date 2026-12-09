//! Casos de uso do app. Dependem só do domínio e das interfaces em [`ports`].

mod configurator;
pub mod ports;
mod settings;

pub use configurator::{Configurator, ModelInfo, Snapshot};
pub use settings::{Loaded, Settings};

#[cfg(test)]
mod tests;
