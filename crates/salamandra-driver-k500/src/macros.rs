//! Buffers de macro do K500-B94: codificar e decodificar os 0x80 bytes de uma macro.
//!
//! Formato lido de `FUN_0040c9f0` (oficial, `StMacro_To_HdMacro`) e conferido com os 32 buffers
//! de fábrica lidos do teclado real (11/12/2026), sem I/O:
//! - bytes 0 e 1: repetições (big-endian; zero vira 1);
//! - a partir do byte 2, cada evento tem 2 bytes `[estado, tecla]`. Bit 7 do estado = soltar
//!   (zero = apertar). Os 7 bits baixos guardam a espera (mínimo 3 se a espera for menor que 4);
//! - espera maior que 127: os 7 bits baixos guardam `espera % 100` (mínimo 3) e vêm mais 4 bytes
//!   `00 03 hh ll` com `espera / 100` em 16 bits;
//! - fim: `00 00`. Sobra do buffer em zero. O oficial reserva 2 bytes no fim (6 para espera longa).

use salamandra_device::Error;

/// Bytes de um buffer de macro (`MacroBufferSize`).
pub const BUFFER_LEN: usize = 0x80;
/// Quantidade de buffers (`MacroBufferNum`); 8 por página de 1024 bytes.
pub const BUFFER_COUNT: usize = 0x20;

/// Um passo da macro: apertar ou soltar uma tecla (uso HID) e esperar `delay_ms` depois.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    /// Uso HID de teclado; `E0`..`E7` são modificadores.
    pub key: u8,
    pub down: bool,
    pub delay_ms: u32,
}

/// Uma macro decodificada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Macro {
    pub repeat: u16,
    pub events: Vec<Event>,
}

/// Monta o buffer de 0x80 bytes, igual ao do oficial. Erro se não couber.
pub fn encode(m: &Macro) -> Result<[u8; BUFFER_LEN], Error> {
    let mut out = [0u8; BUFFER_LEN];
    let repeat = if m.repeat == 0 { 1 } else { m.repeat };
    out[..2].copy_from_slice(&repeat.to_be_bytes());
    let mut pos = 2;
    for e in &m.events {
        if e.key == 0 {
            return Err(Error::Invalid("tecla 0 não existe numa macro".into()));
        }
        let long = e.delay_ms >= 0x80;
        // Mesma regra do oficial: sobram 2 bytes no fim do buffer (6 com espera longa).
        let limit = if long { BUFFER_LEN - 6 } else { BUFFER_LEN - 2 };
        if pos >= limit {
            return Err(Error::Invalid(format!(
                "macro grande demais para um buffer (cabem uns {} eventos)",
                (BUFFER_LEN - 4) / 2
            )));
        }
        let up = if e.down { 0 } else { 0x80 };
        if long {
            let hundreds = e.delay_ms / 100;
            if hundreds > 0xFFFF {
                return Err(Error::Invalid("espera longa demais".into()));
            }
            let rest = ((e.delay_ms % 100) as u8).max(3);
            out[pos] = up | rest;
            out[pos + 1] = e.key;
            out[pos + 2] = 0;
            out[pos + 3] = 3;
            out[pos + 4..pos + 6].copy_from_slice(&(hundreds as u16).to_be_bytes());
            pos += 6;
        } else {
            out[pos] = up | (e.delay_ms as u8).max(3);
            out[pos + 1] = e.key;
            pos += 2;
        }
    }
    Ok(out)
}

/// Lê um buffer de 0x80 bytes. Recusa o que o Salamandra não entende, em vez de adivinhar.
pub fn decode(buf: &[u8]) -> Result<Macro, Error> {
    if buf.len() != BUFFER_LEN {
        return Err(Error::Invalid(format!(
            "buffer de macro: esperava {BUFFER_LEN} bytes, veio {}",
            buf.len()
        )));
    }
    let repeat = u16::from_be_bytes([buf[0], buf[1]]);
    let mut events = Vec::new();
    let mut pos = 2;
    while pos + 1 < BUFFER_LEN {
        let (state, key) = (buf[pos], buf[pos + 1]);
        if state == 0 && key == 0 {
            break;
        }
        pos += 2;
        let mut delay = u32::from(state & 0x7F);
        // Espera longa: `00 03 hh ll` logo depois do evento.
        if buf.get(pos) == Some(&0) && buf.get(pos + 1) == Some(&3) && pos + 3 < BUFFER_LEN {
            let hundreds = u32::from(u16::from_be_bytes([buf[pos + 2], buf[pos + 3]]));
            delay += hundreds * 100;
            pos += 4;
        } else if buf.get(pos) == Some(&0) && buf.get(pos + 1).is_some_and(|b| *b != 0) {
            // Ex.: `00 04 00 64` nos buffers de fábrica: unidade desconhecida, não adivinhar.
            return Err(Error::Invalid(format!(
                "macro com espera de tipo {:02x} que o Salamandra ainda não entende",
                buf[pos + 1]
            )));
        }
        events.push(Event {
            key,
            down: state & 0x80 == 0,
            delay_ms: delay,
        });
    }
    Ok(Macro { repeat, events })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pad(bytes: &[u8]) -> [u8; BUFFER_LEN] {
        let mut b = [0u8; BUFFER_LEN];
        b[..bytes.len()].copy_from_slice(bytes);
        b
    }

    #[test]
    fn decodes_the_factory_buffers_read_from_the_real_keyboard() {
        // Buffer 0 (página DC): F1 aperta e solta.
        let m = decode(&pad(&[0x00, 0x20, 0x02, 0x3A, 0x82, 0x3A])).unwrap();
        assert_eq!(m.repeat, 0x20);
        assert_eq!(
            m.events,
            vec![
                Event {
                    key: 0x3A,
                    down: true,
                    delay_ms: 2
                },
                Event {
                    key: 0x3A,
                    down: false,
                    delay_ms: 2
                },
            ]
        );
        // Buffer 1: Ctrl+A.
        let m = decode(&pad(&[0, 0x20, 2, 0xE0, 2, 0x1E, 0x82, 0x1E, 0x82, 0xE0])).unwrap();
        let keys: Vec<(u8, bool)> = m.events.iter().map(|e| (e.key, e.down)).collect();
        assert_eq!(
            keys,
            [(0xE0, true), (0x1E, true), (0x1E, false), (0xE0, false)]
        );
        // Buffer de página E0: repetição 1.
        assert_eq!(
            decode(&pad(&[0, 1, 1, 0x26, 0x81, 0x26])).unwrap().repeat,
            1
        );
    }

    #[test]
    fn refuses_waits_it_does_not_understand() {
        // `00 04 00 64` (buffers de fábrica 2 e 5) tem unidade desconhecida.
        let r = decode(&pad(&[0, 0x20, 2, 0x20, 0, 4, 0, 0x64, 0x82, 0x20]));
        assert!(r.is_err());
    }

    #[test]
    fn encode_matches_the_official_layout() {
        let m = Macro {
            repeat: 0,
            events: vec![
                Event {
                    key: 0x04,
                    down: true,
                    delay_ms: 50,
                },
                Event {
                    key: 0x04,
                    down: false,
                    delay_ms: 1,
                },
            ],
        };
        let b = encode(&m).unwrap();
        assert_eq!(&b[..8], &[0, 1, 0x32, 0x04, 0x83, 0x04, 0, 0]);
        assert!(b[8..].iter().all(|x| *x == 0));
    }

    #[test]
    fn long_waits_use_the_extension() {
        let m = Macro {
            repeat: 3,
            events: vec![Event {
                key: 0x05,
                down: true,
                delay_ms: 1234,
            }],
        };
        let b = encode(&m).unwrap();
        assert_eq!(&b[..8], &[0, 3, 34, 0x05, 0, 3, 0, 12]);
        // 1234 volta como 1234; 200 vira 203 (o mínimo 3 do oficial).
        assert_eq!(decode(&b).unwrap(), m);
        let m = Macro {
            repeat: 1,
            events: vec![Event {
                key: 0x05,
                down: true,
                delay_ms: 200,
            }],
        };
        assert_eq!(
            decode(&encode(&m).unwrap()).unwrap().events[0].delay_ms,
            203
        );
    }

    #[test]
    fn round_trips_and_refuses_what_does_not_fit() {
        let ev = |k, d| Event {
            key: k,
            down: d,
            delay_ms: 10,
        };
        let m = Macro {
            repeat: 1,
            events: (0..10)
                .flat_map(|i| [ev(4 + i, true), ev(4 + i, false)])
                .collect(),
        };
        assert_eq!(decode(&encode(&m).unwrap()).unwrap(), m);
        let big = Macro {
            repeat: 1,
            events: (0..80).map(|_| ev(4, true)).collect(),
        };
        assert!(encode(&big).is_err());
        assert!(encode(&Macro {
            repeat: 1,
            events: vec![ev(0, true)]
        })
        .is_err());
        assert!(decode(&[0u8; 10]).is_err());
    }

    #[test]
    fn an_empty_macro_is_just_the_header() {
        let b = encode(&Macro {
            repeat: 1,
            events: vec![],
        })
        .unwrap();
        assert_eq!(&b[..3], &[0, 1, 0]);
        assert_eq!(decode(&b).unwrap().events.len(), 0);
    }
}
