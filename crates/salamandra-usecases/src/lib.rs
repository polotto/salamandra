//! Casos de uso do app. Dependem só do domínio e das interfaces em [`ports`].

mod configurator;
mod game_light;
mod keys;
mod lighting;
pub mod ports;
mod settings;

pub use configurator::{Configurator, ModelInfo, Snapshot};
pub use game_light::{GameLight, GameLightState};
pub use keys::{KeyChoice, KeyInfo, Keys, KeysState};
pub use lighting::{LightState, Lighting, PatternInfo, PatternSettings};
pub use settings::{Loaded, Settings};

#[cfg(test)]
mod tests;
