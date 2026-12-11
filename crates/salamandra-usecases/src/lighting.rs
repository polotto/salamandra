//! Luz do teclado K500-B94: ler o estado e trocar padrão, velocidade e brilho.

use salamandra_driver_k500::led;
use serde::Serialize;

use crate::ports::KeyboardGateway;
use salamandra_driver_redragon::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PatternSettings {
    pub speed: u8,
    pub brightness: u8,
    pub color: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ColorInfo {
    pub id: u8,
    pub name_en: &'static str,
    pub name_pt: &'static str,
    /// Cor aleatória: só vale nos padrões com `has_random_color`.
    pub random: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PatternInfo {
    pub id: u8,
    pub name_en: &'static str,
    pub name_pt: &'static str,
    pub has_speed: bool,
    pub has_brightness: bool,
    pub has_color: bool,
    pub has_random_color: bool,
    /// `None` nos padrões sem ajustes no perfil (jogo e desligado).
    pub settings: Option<PatternSettings>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LightState {
    pub active: u8,
    pub patterns: Vec<PatternInfo>,
    pub colors: Vec<ColorInfo>,
    pub speed_min: u8,
    pub speed_max: u8,
    pub brightness_min: u8,
    pub brightness_max: u8,
}

pub struct Lighting {
    gateway: std::sync::Arc<dyn KeyboardGateway + Send + Sync>,
}

impl Lighting {
    pub fn new(gateway: std::sync::Arc<dyn KeyboardGateway + Send + Sync>) -> Self {
        Self { gateway }
    }

    pub fn state(&self) -> Result<LightState, Error> {
        describe(&self.gateway.read_profile()?)
    }

    /// Troca o padrão ativo e, se vierem, a velocidade e o brilho dele.
    pub fn apply(
        &self,
        pattern: u8,
        speed: Option<u8>,
        brightness: Option<u8>,
        color: Option<u8>,
    ) -> Result<LightState, Error> {
        self.gateway.update_profile(&|block| {
            let mut out = led::with_pattern(block, pattern)?;
            if speed.is_some() || brightness.is_some() {
                out = led::with_speed_brightness(&out, pattern, speed, brightness)?;
            }
            if let Some(c) = color {
                out = led::with_color(&out, pattern, c)?;
            }
            Ok(out)
        })?;
        self.state()
    }
}

fn describe(block: &[u8]) -> Result<LightState, Error> {
    let patterns = (1..=led::PATTERNS)
        .filter_map(|id| {
            let (name_en, name_pt) = led::name(id)?;
            let caps = led::capabilities(id)?;
            let settings = led::settings(block, id).ok().map(|s| PatternSettings {
                speed: s.speed,
                brightness: s.brightness,
                color: s.color,
            });
            Some(PatternInfo {
                id,
                name_en,
                name_pt,
                has_speed: caps.speed,
                has_brightness: caps.brightness,
                has_color: caps.color,
                has_random_color: caps.random_color,
                settings,
            })
        })
        .collect();
    Ok(LightState {
        active: led::pattern(block)?,
        patterns,
        colors: led::COLORS
            .iter()
            .enumerate()
            .map(|(i, (name_en, name_pt))| ColorInfo {
                id: i as u8,
                name_en,
                name_pt,
                random: i as u8 == led::COLOR_RANDOM,
            })
            .collect(),
        speed_min: *led::SPEED_RANGE.start(),
        speed_max: *led::SPEED_RANGE.end(),
        brightness_min: *led::BRIGHTNESS_RANGE.start(),
        brightness_max: *led::BRIGHTNESS_RANGE.end(),
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    struct FakeKeyboard(Mutex<Vec<u8>>);

    impl KeyboardGateway for FakeKeyboard {
        fn read_profile(&self) -> Result<Vec<u8>, Error> {
            Ok(self.0.lock().unwrap().clone())
        }

        fn update_profile(&self, change: crate::ports::ProfileChange) -> Result<(), Error> {
            let mut block = self.0.lock().unwrap();
            *block = change(&block)?;
            Ok(())
        }

        fn connected(&self) -> bool {
            true
        }

        fn read_keys(&self) -> Result<Vec<u8>, Error> {
            Err(Error::Invalid("sem teclas neste teste".into()))
        }

        fn update_keys(&self, _: crate::ports::ProfileChange) -> Result<(), Error> {
            Err(Error::Invalid("sem teclas neste teste".into()))
        }
    }

    fn lighting() -> (Lighting, std::sync::Arc<FakeKeyboard>) {
        let mut block = vec![0u8; salamandra_driver_k500::PROFILE_LEN];
        block[led::PATTERN_INDEX] = 14;
        block[57] = 0x44;
        let fake = std::sync::Arc::new(FakeKeyboard(Mutex::new(block)));
        struct Shared(std::sync::Arc<FakeKeyboard>);
        impl KeyboardGateway for Shared {
            fn read_profile(&self) -> Result<Vec<u8>, Error> {
                self.0.read_profile()
            }
            fn update_profile(&self, c: crate::ports::ProfileChange) -> Result<(), Error> {
                self.0.update_profile(c)
            }
            fn connected(&self) -> bool {
                self.0.connected()
            }
            fn read_keys(&self) -> Result<Vec<u8>, Error> {
                self.0.read_keys()
            }
            fn update_keys(&self, c: crate::ports::ProfileChange) -> Result<(), Error> {
                self.0.update_keys(c)
            }
        }
        (
            Lighting::new(std::sync::Arc::new(Shared(fake.clone()))),
            fake,
        )
    }

    #[test]
    fn state_lists_every_pattern_and_the_active_one() {
        let (lighting, _) = lighting();
        let state = lighting.state().unwrap();
        assert_eq!(state.active, 14);
        assert_eq!(state.patterns.len(), 22);
        let p14 = &state.patterns[13];
        assert_eq!(
            p14.settings,
            Some(PatternSettings {
                speed: 4,
                brightness: 4,
                color: 0
            })
        );
        assert!(state.patterns[20].settings.is_none());
        assert!(!state.patterns[0].has_speed);
    }

    #[test]
    fn apply_changes_the_pattern_and_its_settings_only() {
        let (lighting, fake) = lighting();
        let state = lighting.apply(12, Some(2), Some(1), Some(5)).unwrap();
        assert_eq!(state.active, 12);
        assert_eq!(
            state.patterns[11].settings,
            Some(PatternSettings {
                speed: 2,
                brightness: 1,
                color: 5
            })
        );
        // O padrão 14 não mudou.
        assert_eq!(fake.0.lock().unwrap()[57], 0x44);
    }

    #[test]
    fn apply_rejects_bad_values_and_changes_nothing() {
        let (lighting, fake) = lighting();
        let before = fake.0.lock().unwrap().clone();
        assert!(lighting.apply(14, Some(9), None, None).is_err());
        assert!(lighting.apply(40, None, None, None).is_err());
        assert_eq!(*fake.0.lock().unwrap(), before);
    }
}
