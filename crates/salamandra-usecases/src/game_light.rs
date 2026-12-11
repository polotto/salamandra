//! Luz por tecla dos modos de jogo do K500-B94 (Fn + 1 a 5).
//!
//! O teclado não devolve essas cores, então o app guarda as últimas gravadas num arquivo e grava os
//! 5 grupos juntos a cada mudança. Sem arquivo, tudo começa apagado.

use std::sync::Arc;

use salamandra_driver_k500::game::{GROUPS, LEDS};
use salamandra_driver_redragon::Error;
use serde::{Deserialize, Serialize};

use crate::ports::{Files, KeyboardGateway};

const FILE: &str = "keyboard-game-light.json";

/// Cores por grupo e por LED, em `rrggbb` minúsculo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameLightState {
    pub groups: Vec<Vec<String>>,
}

impl GameLightState {
    fn off() -> Self {
        Self {
            groups: vec![vec!["000000".to_string(); LEDS]; GROUPS],
        }
    }

    fn valid(&self) -> bool {
        self.groups.len() == GROUPS && self.groups.iter().all(|g| g.len() == LEDS)
    }
}

pub struct GameLight<F: Files> {
    gateway: Arc<dyn KeyboardGateway + Send + Sync>,
    files: F,
}

fn parse(hex: &str) -> Result<[u8; 3], Error> {
    let h = hex.trim_start_matches('#');
    if h.len() != 6 || !h.is_ascii() {
        return Err(Error::Invalid(format!("cor inválida: {hex}")));
    }
    let byte = |i: usize| {
        u8::from_str_radix(&h[i..i + 2], 16)
            .map_err(|_| Error::Invalid(format!("cor inválida: {hex}")))
    };
    Ok([byte(0)?, byte(2)?, byte(4)?])
}

impl<F: Files> GameLight<F> {
    pub fn new(gateway: Arc<dyn KeyboardGateway + Send + Sync>, files: F) -> Self {
        Self { gateway, files }
    }

    /// As últimas cores gravadas por este app (ou tudo apagado).
    pub fn state(&self) -> Result<GameLightState, Error> {
        let path = self.files.config_path(FILE);
        match self.files.read(&path)? {
            None => Ok(GameLightState::off()),
            Some(text) => serde_json::from_str::<GameLightState>(&text)
                .ok()
                .filter(GameLightState::valid)
                .map_or_else(|| Ok(GameLightState::off()), Ok),
        }
    }

    /// Pinta uma tecla (`led` do `Cfg.ini`) do grupo `group` (0 a 4).
    pub fn set_key(&self, group: usize, led: usize, color: &str) -> Result<GameLightState, Error> {
        self.change(|s| {
            let cell = cell(s, group, led)?;
            *cell = normalize(color)?;
            Ok(())
        })
    }

    /// Pinta todas as teclas do grupo.
    pub fn fill(&self, group: usize, color: &str) -> Result<GameLightState, Error> {
        let color = normalize(color)?;
        self.change(|s| {
            let g = s
                .groups
                .get_mut(group)
                .ok_or_else(|| Error::Invalid(format!("grupo {group} fora de 0 a 4")))?;
            g.iter_mut().for_each(|c| *c = color.clone());
            Ok(())
        })
    }

    fn change(
        &self,
        edit: impl FnOnce(&mut GameLightState) -> Result<(), Error>,
    ) -> Result<GameLightState, Error> {
        let mut state = self.state()?;
        edit(&mut state)?;
        let groups = state
            .groups
            .iter()
            .map(|g| g.iter().map(|c| parse(c)).collect::<Result<Vec<_>, _>>())
            .collect::<Result<Vec<_>, _>>()?;
        self.gateway.set_game_light(&groups)?;
        let json = serde_json::to_string(&state).map_err(|e| Error::Io(e.to_string()))?;
        self.files.write(&self.files.config_path(FILE), &json)?;
        Ok(state)
    }
}

fn normalize(color: &str) -> Result<String, Error> {
    parse(color).map(|[r, g, b]| format!("{r:02x}{g:02x}{b:02x}"))
}

fn cell(s: &mut GameLightState, group: usize, led: usize) -> Result<&mut String, Error> {
    s.groups
        .get_mut(group)
        .ok_or_else(|| Error::Invalid(format!("grupo {group} fora de 0 a 4")))?
        .get_mut(led)
        .ok_or_else(|| Error::Invalid(format!("LED {led} fora de 0 a {}", LEDS - 1)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Mutex;

    #[derive(Clone, Default)]
    struct Mem(Arc<Mutex<HashMap<String, String>>>);
    impl Files for Mem {
        fn read(&self, path: &str) -> Result<Option<String>, Error> {
            Ok(self.0.lock().unwrap().get(path).cloned())
        }
        fn write(&self, path: &str, text: &str) -> Result<(), Error> {
            self.0.lock().unwrap().insert(path.into(), text.into());
            Ok(())
        }
        fn config_path(&self, name: &str) -> String {
            name.into()
        }
    }

    #[derive(Default)]
    struct Gw {
        sent: Mutex<Vec<Vec<Vec<[u8; 3]>>>>,
        fail: bool,
    }
    impl KeyboardGateway for Gw {
        fn read_profile(&self) -> Result<Vec<u8>, Error> {
            Err(Error::Invalid("x".into()))
        }
        fn update_profile(&self, _: crate::ports::ProfileChange) -> Result<(), Error> {
            Err(Error::Invalid("x".into()))
        }
        fn connected(&self) -> bool {
            true
        }
        fn read_keys(&self) -> Result<Vec<u8>, Error> {
            Err(Error::Invalid("x".into()))
        }
        fn update_keys(&self, _: crate::ports::ProfileChange) -> Result<(), Error> {
            Err(Error::Invalid("x".into()))
        }
        fn set_game_light(&self, groups: &[Vec<[u8; 3]>]) -> Result<(), Error> {
            if self.fail {
                return Err(Error::Invalid("sem teclado".into()));
            }
            self.sent.lock().unwrap().push(groups.to_vec());
            Ok(())
        }
    }

    fn setup(fail: bool) -> (GameLight<Mem>, Arc<Gw>, Mem) {
        let gw = Arc::new(Gw {
            fail,
            ..Default::default()
        });
        let mem = Mem::default();
        (GameLight::new(gw.clone(), mem.clone()), gw, mem)
    }

    #[test]
    fn starts_off_and_paints_one_key() {
        let (g, gw, _) = setup(false);
        assert!(g
            .state()
            .unwrap()
            .groups
            .iter()
            .all(|x| x.iter().all(|c| c == "000000")));
        let s = g.set_key(1, 5, "#FF8000").unwrap();
        assert_eq!(s.groups[1][5], "ff8000");
        let sent = gw.sent.lock().unwrap();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0][1][5], [0xFF, 0x80, 0]);
        assert_eq!(sent[0][0][5], [0, 0, 0]);
    }

    #[test]
    fn keeps_the_colors_between_calls() {
        let (g, _, _) = setup(false);
        g.set_key(0, 1, "ff0000").unwrap();
        g.fill(2, "0000ff").unwrap();
        let s = g.state().unwrap();
        assert_eq!(s.groups[0][1], "ff0000");
        assert!(s.groups[2].iter().all(|c| c == "0000ff"));
    }

    #[test]
    fn does_not_save_when_the_keyboard_fails() {
        let (g, _, mem) = setup(true);
        assert!(g.set_key(0, 0, "ffffff").is_err());
        assert!(mem.0.lock().unwrap().is_empty());
    }

    #[test]
    fn refuses_bad_input_without_touching_the_keyboard() {
        let (g, gw, _) = setup(false);
        assert!(g.set_key(5, 0, "ffffff").is_err());
        assert!(g.set_key(0, LEDS, "ffffff").is_err());
        assert!(g.set_key(0, 0, "xyz").is_err());
        assert!(g.fill(9, "ffffff").is_err());
        assert!(gw.sent.lock().unwrap().is_empty());
    }

    #[test]
    fn ignores_a_broken_saved_file() {
        let (g, _, mem) = setup(false);
        mem.0.lock().unwrap().insert(FILE.into(), "{ruim".into());
        assert!(g.state().unwrap().groups.iter().all(|x| x.len() == LEDS));
    }
}
