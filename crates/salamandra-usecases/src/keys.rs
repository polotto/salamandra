//! Teclas do K500-B94: listar a função de cada uma e trocar uma por vez.

use std::sync::Arc;

use salamandra_driver_k500::keys::MacroMode;
use salamandra_driver_k500::keys::{self, Entry};
use salamandra_driver_k500::macros::{self, Event, Macro};
use salamandra_driver_redragon::Error;
use serde::{Deserialize, Serialize};

use crate::ports::KeyboardGateway;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeyInfo {
    /// Posição na matriz do teclado.
    pub index: usize,
    /// Nome da função atual (tecla, mídia ou função do teclado).
    pub name: String,
    /// `false` para luz, macro e Fn: o Salamandra troca teclas comuns, modificadores e mídia.
    pub editable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeyChoice {
    /// Uso HID (teclado) ou uso de consumidor de 16 bits (`media`).
    pub usage: u16,
    pub name: &'static str,
    pub media: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeysState {
    pub keys: Vec<KeyInfo>,
    pub choices: Vec<KeyChoice>,
}

/// Um passo de macro como o front vê.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroStep {
    pub key: u8,
    pub down: bool,
    pub delay_ms: u32,
}

/// Um dos 32 buffers de macro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MacroSlot {
    /// De 1 a 32.
    pub slot: usize,
    pub repeat: u16,
    pub steps: Vec<MacroStep>,
    /// `false` quando o buffer tem um formato que o Salamandra não entende (não editar).
    pub supported: bool,
    /// Nomes das teclas dos passos, na mesma ordem.
    pub names: Vec<String>,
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

    /// Os 32 buffers de macro, os vazios inclusive.
    pub fn macros(&self) -> Result<Vec<MacroSlot>, Error> {
        let pages = self.gateway.read_macro_pages()?;
        let slots = pages
            .iter()
            .flat_map(|p| p.chunks(macros::BUFFER_LEN))
            .enumerate()
            .map(|(i, buf)| match macros::decode(buf) {
                Ok(m) => MacroSlot {
                    slot: i + 1,
                    repeat: m.repeat,
                    names: m.events.iter().map(|e| key_label(e.key)).collect(),
                    steps: m
                        .events
                        .iter()
                        .map(|e| MacroStep {
                            key: e.key,
                            down: e.down,
                            delay_ms: e.delay_ms,
                        })
                        .collect(),
                    supported: true,
                },
                Err(_) => MacroSlot {
                    slot: i + 1,
                    repeat: 1,
                    steps: vec![],
                    names: vec![],
                    supported: false,
                },
            })
            .collect();
        Ok(slots)
    }

    /// Grava a macro `slot` (1 a 32) com as proteções do driver e devolve a lista nova.
    pub fn set_macro(
        &self,
        slot: usize,
        repeat: u16,
        steps: Vec<MacroStep>,
    ) -> Result<Vec<MacroSlot>, Error> {
        if !(1..=macros::BUFFER_COUNT).contains(&slot) {
            return Err(Error::Invalid("macro de 1 a 32".into()));
        }
        let events = steps
            .into_iter()
            .map(|s| Event {
                key: s.key,
                down: s.down,
                delay_ms: s.delay_ms,
            })
            .collect();
        self.gateway
            .set_macro(slot - 1, &Macro { repeat, events })?;
        self.macros()
    }

    /// A tecla `index` passa a disparar a macro `slot` (1 a 32). `mode`: `count`, `held` ou `press`.
    pub fn assign_macro(&self, index: usize, slot: usize, mode: &str) -> Result<KeysState, Error> {
        if !(1..=macros::BUFFER_COUNT).contains(&slot) {
            return Err(Error::Invalid("macro de 1 a 32".into()));
        }
        let mode = match mode {
            "count" => MacroMode::Count,
            "held" => MacroMode::UntilReleased,
            "press" => MacroMode::UntilPressed,
            _ => return Err(Error::Invalid("modo: count, held ou press".into())),
        };
        self.gateway
            .update_keys(&|matrix| keys::with_macro(matrix, index, slot - 1, mode))?;
        self.state()
    }

    /// Troca a tecla `index` para o uso HID `usage` (ou para a mídia `usage` se `media`),
    /// com as proteções do driver.
    pub fn set(&self, index: usize, usage: u16, media: bool) -> Result<KeysState, Error> {
        self.gateway.update_keys(&|matrix| {
            if media {
                keys::with_media(matrix, index, usage)
            } else {
                let usage = u8::try_from(usage)
                    .map_err(|_| Error::Invalid(format!("uso HID 0x{usage:04x} inválido")))?;
                keys::with_key(matrix, index, usage)
            }
        })?;
        self.state()
    }
}

fn key_label(usage: u8) -> String {
    keys::usage_name(usage)
        .map(str::to_string)
        .unwrap_or_else(|| format!("0x{usage:02x}"))
}

fn describe(matrix: &[u8]) -> Result<KeysState, Error> {
    let mut list = Vec::new();
    let fn_layer = keys::FN_FIRST..keys::FN_FIRST + keys::FN_COUNT;
    for index in (0..salamandra_driver_k500::KEY_SLOTS).chain(fn_layer) {
        let entry = keys::resolve(matrix, index)?;
        if entry == Entry::Empty {
            continue;
        }
        list.push(KeyInfo {
            index,
            name: keys::describe(entry),
            editable: matches!(
                entry,
                Entry::Key(_)
                    | Entry::Modifier(_)
                    | Entry::Media(_)
                    | Entry::Function {
                        kind: keys::MACRO_KIND,
                        ..
                    }
            ),
        });
    }
    let choices = (keys::KEY_FIRST..=keys::KEY_LAST)
        .chain(keys::MODIFIER_FIRST..=keys::MODIFIER_LAST)
        .filter_map(|usage| {
            Some(KeyChoice {
                usage: usage as u16,
                name: keys::usage_name(usage)?,
                media: false,
            })
        })
        .chain(keys::MEDIA.iter().map(|(usage, name)| KeyChoice {
            usage: *usage,
            name,
            media: true,
        }))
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
        assert!(state.keys[4].editable, "mídia se troca");
        assert_eq!(state.keys[4].name, "media:volume-down");
        assert!(state.choices.iter().any(|c| c.media && c.name == "play"));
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
    fn set_changes_one_key_or_media_and_refuses_bad_input() {
        let (keys, fake) = keys();
        let state = keys.set(1, 0x1D, false).unwrap();
        assert_eq!(state.keys[1].name, "z");
        assert_eq!(&fake.0.lock().unwrap()[4..8], &[0, 0, 0, 0x1D]);
        let state = keys.set(1, 0x00CD, true).unwrap();
        assert_eq!(state.keys[1].name, "media:play");
        let before = fake.0.lock().unwrap().clone();
        assert!(keys.set(1, 0x1234, true).is_err());
        assert!(keys.set(1, 0x01, false).is_err());
        assert_eq!(*fake.0.lock().unwrap(), before);
    }

    /// Teclado de mentira com macros: guarda a matriz e as 32 macros.
    struct MFake {
        matrix: Mutex<Vec<u8>>,
        pages: Mutex<Vec<Vec<u8>>>,
    }

    impl KeyboardGateway for MFake {
        fn read_profile(&self) -> Result<Vec<u8>, Error> {
            Err(Error::Invalid("sem perfil".into()))
        }
        fn update_profile(&self, _: crate::ports::ProfileChange) -> Result<(), Error> {
            Err(Error::Invalid("sem perfil".into()))
        }
        fn connected(&self) -> bool {
            true
        }
        fn read_keys(&self) -> Result<Vec<u8>, Error> {
            Ok(self.matrix.lock().unwrap().clone())
        }
        fn update_keys(&self, change: crate::ports::ProfileChange) -> Result<(), Error> {
            let mut m = self.matrix.lock().unwrap();
            *m = change(&m)?;
            Ok(())
        }
        fn read_macro_pages(&self) -> Result<Vec<Vec<u8>>, Error> {
            Ok(self.pages.lock().unwrap().clone())
        }
        fn set_macro(&self, buffer: usize, m: &Macro) -> Result<(), Error> {
            let encoded = macros::encode(m)?;
            let mut pages = self.pages.lock().unwrap();
            let (page, at) = (buffer / 8, (buffer % 8) * macros::BUFFER_LEN);
            pages[page][at..at + macros::BUFFER_LEN].copy_from_slice(&encoded);
            Ok(())
        }
    }

    fn mkeys() -> (Keys, Arc<MFake>) {
        let (keys, plain) = keys();
        let matrix = plain.0.lock().unwrap().clone();
        let mut pages = vec![vec![0u8; 1024]; 4];
        // Buffer 1 de fábrica (F1) e buffer 3 com espera que não entendemos.
        pages[0][..6].copy_from_slice(&[0, 0x20, 2, 0x3A, 0x82, 0x3A]);
        pages[0][0x100..0x108].copy_from_slice(&[0, 0x20, 2, 0x20, 0, 4, 0, 0x64]);
        let fake = Arc::new(MFake {
            matrix: Mutex::new(matrix),
            pages: Mutex::new(pages),
        });
        drop(keys);
        (Keys::new(fake.clone()), fake)
    }

    #[test]
    fn macros_lists_32_slots_with_names_and_flags_unsupported_ones() {
        let (keys, _) = mkeys();
        let list = keys.macros().unwrap();
        assert_eq!(list.len(), 32);
        assert_eq!(list[0].slot, 1);
        assert!(list[0].supported);
        assert_eq!(list[0].names, ["f1", "f1"]);
        assert_eq!(list[0].repeat, 0x20);
        assert!(!list[2].supported, "espera 00 04 desconhecida");
        assert!(list[1].supported && list[1].steps.is_empty());
    }

    #[test]
    fn set_macro_writes_one_slot_and_refuses_bad_input() {
        let (keys, fake) = mkeys();
        let step = |key, down| MacroStep {
            key,
            down,
            delay_ms: 10,
        };
        let list = keys
            .set_macro(32, 1, vec![step(0x0B, true), step(0x0B, false)])
            .unwrap();
        assert_eq!(list[31].names, ["h", "h"]);
        assert_eq!(
            &fake.pages.lock().unwrap()[3][0x380..0x386],
            &[0, 1, 10, 0x0B, 0x8A, 0x0B]
        );
        let before = fake.pages.lock().unwrap().clone();
        assert!(keys.set_macro(0, 1, vec![]).is_err());
        assert!(keys.set_macro(33, 1, vec![]).is_err());
        assert!(keys.set_macro(5, 1, vec![step(0, true)]).is_err());
        assert_eq!(*fake.pages.lock().unwrap(), before);
    }

    #[test]
    fn assign_macro_points_a_key_at_a_slot_and_shows_it() {
        let (keys, fake) = mkeys();
        let state = keys.assign_macro(1, 32, "held").unwrap();
        assert_eq!(state.keys[1].name, "macro:32");
        assert!(state.keys[1].editable);
        assert_eq!(&fake.matrix.lock().unwrap()[4..8], &[0x10, 0, 4, 31]);
        let state = keys.assign_macro(1, 3, "press").unwrap();
        assert_eq!(&fake.matrix.lock().unwrap()[4..8], &[0x10, 0, 2, 2]);
        assert_eq!(state.keys[1].name, "macro:3");
        let before = fake.matrix.lock().unwrap().clone();
        assert!(keys.assign_macro(1, 0, "count").is_err());
        assert!(keys.assign_macro(1, 1, "x").is_err());
        assert_eq!(*fake.matrix.lock().unwrap(), before);
        // Voltar para tecla comum.
        keys.set(1, 0x35, false).unwrap();
        assert_eq!(&fake.matrix.lock().unwrap()[4..8], &[0, 0, 0, 0x35]);
    }
}
