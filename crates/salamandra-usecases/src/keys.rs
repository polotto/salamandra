//! Teclas do K500-B94: listar a função de cada uma e trocar uma por vez.

use std::sync::Arc;

use salamandra_driver_k500::keys::{self, Entry};
use salamandra_driver_redragon::Error;
use serde::Serialize;

use crate::ports::KeyboardGateway;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeyInfo {
    /// Posição na matriz do teclado.
    pub index: usize,
    /// Nome da função atual (tecla, mídia ou função do teclado).
    pub name: String,
    /// `false` para mídia, luz, macro e Fn: o Salamandra só troca teclas comuns e modificadores.
    pub editable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeyChoice {
    pub usage: u8,
    pub name: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeysState {
    pub keys: Vec<KeyInfo>,
    pub choices: Vec<KeyChoice>,
}

pub struct Keys {
    gateway: Arc<dyn KeyboardGateway + Send + Sync>,
}

impl Keys {
    pub fn new(gateway: Arc<dyn KeyboardGateway + Send + Sync>) -> Self {
        Self { gateway }
    }

    /// O teclado está ligado (só olha as interfaces USB).
    pub fn connected(&self) -> bool {
        self.gateway.connected()
    }

    pub fn state(&self) -> Result<KeysState, Error> {
        describe(&self.gateway.read_keys()?)
    }

    /// Troca a tecla `index` para o uso HID `usage`, com as proteções do driver.
    pub fn set(&self, index: usize, usage: u8) -> Result<KeysState, Error> {
        self.gateway
            .update_keys(&|matrix| keys::with_key(matrix, index, usage))?;
        self.state()
    }
}

fn describe(matrix: &[u8]) -> Result<KeysState, Error> {
    let mut list = Vec::new();
    for index in 0..salamandra_driver_k500::KEY_SLOTS {
        let entry = keys::resolve(matrix, index)?;
        if entry == Entry::Empty {
            continue;
        }
        list.push(KeyInfo {
            index,
            name: keys::describe(entry),
            editable: matches!(entry, Entry::Key(_) | Entry::Modifier(_)),
        });
    }
    let choices = (keys::KEY_FIRST..=keys::KEY_LAST)
        .chain(keys::MODIFIER_FIRST..=keys::MODIFIER_LAST)
        .filter_map(|usage| {
            Some(KeyChoice {
                usage,
                name: keys::usage_name(usage)?,
            })
        })
        .collect();
    Ok(KeysState {
        keys: list,
        choices,
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    struct Fake(Mutex<Vec<u8>>, bool);

    impl KeyboardGateway for Fake {
        fn read_profile(&self) -> Result<Vec<u8>, Error> {
            Err(Error::Invalid("sem perfil neste teste".into()))
        }
        fn update_profile(&self, _: crate::ports::ProfileChange) -> Result<(), Error> {
            Err(Error::Invalid("sem perfil neste teste".into()))
        }
        fn connected(&self) -> bool {
            self.1
        }
        fn read_keys(&self) -> Result<Vec<u8>, Error> {
            Ok(self.0.lock().unwrap().clone())
        }
        fn update_keys(&self, change: crate::ports::ProfileChange) -> Result<(), Error> {
            let mut matrix = self.0.lock().unwrap();
            *matrix = change(&matrix)?;
            Ok(())
        }
    }

    fn keys() -> (Keys, Arc<Fake>) {
        let mut m = vec![0u8; salamandra_driver_k500::KEY_MATRIX_LEN];
        for i in 0..salamandra_driver_k500::KEY_SLOTS {
            m[i * 4 + 3] = 0x04 + (i % 20) as u8;
        }
        m[4 * 4..4 * 4 + 4].copy_from_slice(&[4, 0, 0, 0xEA]); // mídia
        let fake = Arc::new(Fake(Mutex::new(m), true));
        (Keys::new(fake.clone()), fake)
    }

    #[test]
    fn state_lists_keys_and_marks_only_plain_keys_as_editable() {
        let (keys, _) = keys();
        let state = keys.state().unwrap();
        assert_eq!(state.keys[0].name, "a");
        assert!(state.keys[0].editable);
        assert!(!state.keys[4].editable, "mídia não se troca");
        assert!(state.choices.iter().any(|c| c.name == "f5"));
        assert!(state.choices.iter().any(|c| c.name == "lshift"));
    }

    #[test]
    fn connected_follows_the_gateway() {
        let (_, _) = keys();
        let off = Keys::new(Arc::new(Fake(Mutex::new(vec![]), false)));
        assert!(!off.connected());
        assert!(keys().0.connected());
    }

    #[test]
    fn set_changes_one_key_and_refuses_media() {
        let (keys, fake) = keys();
        let state = keys.set(1, 0x1D).unwrap();
        assert_eq!(state.keys[1].name, "z");
        assert_eq!(&fake.0.lock().unwrap()[4..8], &[0, 0, 0, 0x1D]);
        let before = fake.0.lock().unwrap().clone();
        assert!(keys.set(4, 0x04).is_err());
        assert!(keys.set(1, 0x01).is_err());
        assert_eq!(*fake.0.lock().unwrap(), before);
    }
}
