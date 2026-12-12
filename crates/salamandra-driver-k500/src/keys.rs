//! Matriz de teclas do K500-B94 (página `0xD4`): 1024 bytes, entradas de 4 bytes.
//!
//! Formato decodificado da leitura real do teclado (10/12/2026) e de `FUN_0040cea0`.
//! Sem I/O: tudo aqui é função pura e testável sem o teclado.
//!
//! Byte 0 de cada entrada é o tipo:
//! - `00`: tecla comum, uso HID de teclado no byte 3;
//! - `02`: indireta, o byte 3 é o índice da entrada extra (em `KEY_SLOTS + byte 3`);
//! - `04`: mídia, uso de consumidor de 16 bits nos bytes 2 e 3;
//! - `06`: modificador, código `E0` a `E7` no byte 3;
//! - outros (`0B`, `0C`, `0D`, `0E`, `12`, `20`): funções do teclado (luz, perfil, macro).
//!   O Salamandra lê, mas não grava sobre elas.

use salamandra_device::Error;

use crate::{KEY_MATRIX_LEN, KEY_SLOTS};

/// Uma entrada da matriz já decodificada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    Empty,
    /// Uso HID de teclado (`04` a `65`).
    Key(u8),
    /// Modificador (`E0` a `E7`).
    Modifier(u8),
    /// Uso de consumidor (mídia).
    Media(u16),
    /// Aponta para a entrada extra com esse índice.
    Indirect(u8),
    /// Função do teclado (tipo e valor brutos), por exemplo luz ou macro.
    Function {
        kind: u8,
        value: u32,
    },
}

/// Nomes dos usos HID de teclado `04` a `65` (tabela de usos padrão, página 7).
const KEY_NAMES: &[&str] = &[
    "a",
    "b",
    "c",
    "d",
    "e",
    "f",
    "g",
    "h",
    "i",
    "j",
    "k",
    "l",
    "m",
    "n",
    "o",
    "p",
    "q",
    "r",
    "s",
    "t",
    "u",
    "v",
    "w",
    "x",
    "y",
    "z",
    "1",
    "2",
    "3",
    "4",
    "5",
    "6",
    "7",
    "8",
    "9",
    "0",
    "enter",
    "esc",
    "backspace",
    "tab",
    "space",
    "-",
    "=",
    "[",
    "]",
    "\\",
    "#",
    ";",
    "'",
    "`",
    ",",
    ".",
    "/",
    "capslock",
    "f1",
    "f2",
    "f3",
    "f4",
    "f5",
    "f6",
    "f7",
    "f8",
    "f9",
    "f10",
    "f11",
    "f12",
    "printscreen",
    "scrolllock",
    "pause",
    "insert",
    "home",
    "pageup",
    "delete",
    "end",
    "pagedown",
    "right",
    "left",
    "down",
    "up",
    "numlock",
    "kp/",
    "kp*",
    "kp-",
    "kp+",
    "kpenter",
    "kp1",
    "kp2",
    "kp3",
    "kp4",
    "kp5",
    "kp6",
    "kp7",
    "kp8",
    "kp9",
    "kp0",
    "kp.",
    "iso\\",
    "menu",
    "power",
    "kp=",
];

const MODIFIER_NAMES: [&str; 8] = [
    "lctrl", "lshift", "lalt", "lgui", "rctrl", "rshift", "ralt", "rgui",
];

/// Primeiro e último uso de tecla comum que o Salamandra grava (acima de `65` ficam
/// energia e `=` do teclado numérico, que só aparecem na leitura).
pub const KEY_FIRST: u8 = 0x04;
pub const KEY_LAST: u8 = 0x65;
const KEY_NAMED_LAST: u8 = 0x67;
/// Primeiro e último código de modificador.
pub const MODIFIER_FIRST: u8 = 0xE0;
pub const MODIFIER_LAST: u8 = 0xE7;

/// Nome curto de um uso de tecla ou modificador.
pub fn usage_name(usage: u8) -> Option<&'static str> {
    match usage {
        KEY_FIRST..=KEY_NAMED_LAST => Some(KEY_NAMES[(usage - KEY_FIRST) as usize]),
        MODIFIER_FIRST..=MODIFIER_LAST => Some(MODIFIER_NAMES[(usage - MODIFIER_FIRST) as usize]),
        _ => None,
    }
}

/// Uso a partir de um nome (`a`, `f5`, `lshift`) ou de um número (`0x1d`, `29`).
pub fn parse_usage(text: &str) -> Result<u8, Error> {
    let lower = text.to_ascii_lowercase();
    if let Some(i) = KEY_NAMES.iter().position(|n| *n == lower) {
        return Ok(KEY_FIRST + i as u8);
    }
    if let Some(i) = MODIFIER_NAMES.iter().position(|n| *n == lower) {
        return Ok(MODIFIER_FIRST + i as u8);
    }
    let number = match lower.strip_prefix("0x") {
        Some(hex) => u8::from_str_radix(hex, 16).ok(),
        None => lower.parse::<u8>().ok(),
    };
    number
        .filter(|u| {
            (KEY_FIRST..=KEY_LAST).contains(u) || (MODIFIER_FIRST..=MODIFIER_LAST).contains(u)
        })
        .ok_or_else(|| Error::Invalid(format!("tecla desconhecida: {text}")))
}

/// Usos de consumidor (mídia) padrão do HID. Confirmados no teclado real (11/12/2026): 0xCD (play) e 0xE2 (mute)
/// gravados e testados ao vivo; 0xE9 e 0xEA lidos de fábrica; 0xB6 e 0xB5 testados ao vivo no macOS. Os demais
/// (0xB7, 0x0183, 0x018A, 0x0223, 0x0194, 0x0192) seguem a tabela de uso de consumidor e não fizeram nada no macOS;
/// conferir no Windows e no Linux.
pub const MEDIA: &[(u16, &str)] = &[
    (0x00CD, "play"),
    (0x00B7, "stop"),
    (0x00B6, "previous"),
    (0x00B5, "next"),
    (0x00E9, "volume-up"),
    (0x00EA, "volume-down"),
    (0x00E2, "mute"),
    (0x0183, "media-player"),
    (0x018A, "mail"),
    (0x0223, "home-page"),
    (0x0194, "my-computer"),
    (0x0192, "calculator"),
];

/// Nome curto de um uso de mídia.
pub fn media_name(usage: u16) -> Option<&'static str> {
    MEDIA.iter().find(|(u, _)| *u == usage).map(|(_, n)| *n)
}

/// Uso de mídia a partir do nome (`play`, `volume-up`), sem prefixo.
pub fn parse_media(text: &str) -> Option<u16> {
    let lower = text.to_ascii_lowercase();
    MEDIA.iter().find(|(_, n)| *n == lower).map(|(u, _)| *u)
}

fn check_matrix(matrix: &[u8]) -> Result<(), Error> {
    if matrix.len() != KEY_MATRIX_LEN {
        return Err(Error::Invalid(format!(
            "matriz de teclas com {} bytes (esperado {KEY_MATRIX_LEN})",
            matrix.len()
        )));
    }
    Ok(())
}

/// Matriz plausível para gravar de volta: o teclado devolve zeros por instantes
/// ao mudar de padrão de luz, e uma matriz toda zerada apagaria todas as teclas.
pub fn check_matrix_block(matrix: &[u8]) -> Result<(), Error> {
    check_matrix(matrix)?;
    let keys = (0..KEY_SLOTS)
        .filter(|&i| !matches!(entry(matrix, i), Ok(Entry::Empty)))
        .count();
    if keys < KEY_SLOTS / 2 {
        return Err(Error::Invalid(
            "matriz de teclas quase vazia (leitura incompleta?); nada foi gravado".into(),
        ));
    }
    Ok(())
}

/// Entrada `index` (0 a `0xFF`) como está na matriz, sem seguir indireção.
pub fn entry(matrix: &[u8], index: usize) -> Result<Entry, Error> {
    check_matrix(matrix)?;
    let at = index * 4;
    let raw = matrix
        .get(at..at + 4)
        .ok_or_else(|| Error::Invalid(format!("entrada {index} fora da matriz")))?;
    Ok(match raw[0] {
        0x00 if raw[3] == 0 => Entry::Empty,
        0x00 => Entry::Key(raw[3]),
        0x02 => Entry::Indirect(raw[3]),
        0x04 => Entry::Media(u16::from_be_bytes([raw[2], raw[3]])),
        0x06 => Entry::Modifier(raw[3]),
        kind => Entry::Function {
            kind,
            value: u32::from_be_bytes([0, raw[1], raw[2], raw[3]]),
        },
    })
}

/// Primeira entrada da camada Fn de mídia: Fn + F1 a F12 são as entradas 180 a 191 (extras 48 a 59),
/// lidas direto pelo firmware, sem indireção (`RE-FINDINGS.md`, "Modo jogo: dados funcionam").
pub const FN_FIRST: usize = KEY_SLOTS + 48;
/// Quantas teclas Fn + F há (F1 a F12).
pub const FN_COUNT: usize = 12;

/// `true` se `index` é uma das entradas Fn + F1 a F12.
pub fn is_fn_entry(index: usize) -> bool {
    (FN_FIRST..FN_FIRST + FN_COUNT).contains(&index)
}

/// Função da tecla `index` (0 a `KEY_SLOTS - 1`) ou da entrada Fn + F (`FN_FIRST`...), seguindo a
/// indireção uma vez.
pub fn resolve(matrix: &[u8], index: usize) -> Result<Entry, Error> {
    if is_fn_entry(index) {
        return entry(matrix, index);
    }
    if index >= KEY_SLOTS {
        return Err(Error::Invalid(format!(
            "tecla {index} fora de 0 a {}",
            KEY_SLOTS - 1
        )));
    }
    match entry(matrix, index)? {
        Entry::Indirect(extra) => entry(matrix, KEY_SLOTS + extra as usize),
        other => Ok(other),
    }
}

/// Texto curto da função: nome da tecla, mídia ou função bruta.
pub fn describe(entry: Entry) -> String {
    match entry {
        Entry::Empty => "(vazia)".into(),
        Entry::Key(u) | Entry::Modifier(u) => usage_name(u)
            .map(str::to_string)
            .unwrap_or_else(|| format!("uso 0x{u:02x}")),
        Entry::Media(u) => media_name(u)
            .map(|n| format!("media:{n}"))
            .unwrap_or_else(|| format!("mídia 0x{u:04x}")),
        Entry::Indirect(i) => format!("-> extra {i}"),
        Entry::Function {
            kind: MACRO_KIND,
            value,
        } => format!("macro:{}", (value & 0xFF) + 1),
        Entry::Function { kind, value } => format!("função {kind:02x}:{value:06x}"),
    }
}

/// Cópia da matriz com a tecla `index` trocada para o uso `usage` (tecla comum ou
/// modificador). Só troca teclas que hoje são teclas comuns ou modificadores:
/// mídia, luz e macro ficam como estão. Na indireção, muda a entrada extra.
/// Só os 4 bytes da entrada mudam.
pub fn with_key(matrix: &[u8], index: usize, usage: u8) -> Result<Vec<u8>, Error> {
    check_matrix_block(matrix)?;
    let current = resolve(matrix, index)?;
    if !swappable(current) {
        return Err(Error::Invalid(format!(
            "a tecla {index} hoje é {}; só troco teclas comuns, modificadores, mídia e macros",
            describe(current)
        )));
    }
    let (kind, code) = if (MODIFIER_FIRST..=MODIFIER_LAST).contains(&usage) {
        (0x06, usage)
    } else if (KEY_FIRST..=KEY_LAST).contains(&usage) {
        (0x00, usage)
    } else {
        return Err(Error::Invalid(format!("uso 0x{usage:02x} não permitido")));
    };
    let slot = match entry(matrix, index)? {
        Entry::Indirect(extra) => KEY_SLOTS + extra as usize,
        _ => index,
    };
    let mut out = matrix.to_vec();
    out[slot * 4..slot * 4 + 4].copy_from_slice(&[kind, 0, 0, code]);
    Ok(out)
}

/// Tipo de entrada que o Salamandra sabe trocar: tecla, modificador, mídia ou macro.
fn swappable(entry: Entry) -> bool {
    matches!(
        entry,
        Entry::Key(_)
            | Entry::Modifier(_)
            | Entry::Media(_)
            | Entry::Function {
                kind: MACRO_KIND,
                ..
            }
    )
}

/// Tipo da entrada que dispara uma macro (`FUN_0040c2c0`: `0x10`, modo, buffer).
pub const MACRO_KIND: u8 = 0x10;

/// Como a macro repete (textos do oficial: `tc_macro_loop1` a `3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacroMode {
    /// Repete o número de vezes gravado no buffer.
    Count,
    /// Repete enquanto a tecla fica apertada (byte `04`, confirmado no teclado real).
    UntilReleased,
    /// Aperta uma vez e repete até apertar de novo (byte `02`, confirmado no teclado real).
    UntilPressed,
}

impl MacroMode {
    fn byte(self) -> u8 {
        match self {
            MacroMode::Count => 1,
            MacroMode::UntilPressed => 2,
            MacroMode::UntilReleased => 4,
        }
    }
}

/// Cópia da matriz com a tecla `index` disparando o buffer de macro `buffer` (0 a 31).
/// Mesmas proteções de `with_key`. A macro em si vai por `Keyboard::set_macro`.
pub fn with_macro(
    matrix: &[u8],
    index: usize,
    buffer: usize,
    mode: MacroMode,
) -> Result<Vec<u8>, Error> {
    check_matrix_block(matrix)?;
    if buffer >= crate::macros::BUFFER_COUNT {
        return Err(Error::Invalid(format!(
            "buffer de macro {buffer} fora de 0 a {}",
            crate::macros::BUFFER_COUNT - 1
        )));
    }
    let current = resolve(matrix, index)?;
    if !swappable(current) {
        return Err(Error::Invalid(format!(
            "a tecla {index} hoje é {}; só troco teclas comuns, modificadores, mídia e macros",
            describe(current)
        )));
    }
    let slot = match entry(matrix, index)? {
        Entry::Indirect(extra) => KEY_SLOTS + extra as usize,
        _ => index,
    };
    let mut out = matrix.to_vec();
    out[slot * 4..slot * 4 + 4].copy_from_slice(&[MACRO_KIND, 0, mode.byte(), buffer as u8]);
    Ok(out)
}

/// Cópia da matriz com a tecla `index` trocada por uma tecla de mídia (`usage` da tabela
/// `MEDIA`). Mesmas proteções de `with_key`: só troca tecla comum, modificador ou mídia.
pub fn with_media(matrix: &[u8], index: usize, usage: u16) -> Result<Vec<u8>, Error> {
    check_matrix_block(matrix)?;
    if media_name(usage).is_none() {
        return Err(Error::Invalid(format!("mídia 0x{usage:04x} não permitida")));
    }
    let current = resolve(matrix, index)?;
    if !swappable(current) {
        return Err(Error::Invalid(format!(
            "a tecla {index} hoje é {}; só troco teclas comuns, modificadores, mídia e macros",
            describe(current)
        )));
    }
    let slot = match entry(matrix, index)? {
        Entry::Indirect(extra) => KEY_SLOTS + extra as usize,
        _ => index,
    };
    let mut out = matrix.to_vec();
    let [hi, lo] = usage.to_be_bytes();
    out[slot * 4..slot * 4 + 4].copy_from_slice(&[0x04, 0, hi, lo]);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fn_layer_media_entries_resolve_and_swap() {
        let mut m = vec![0u8; KEY_MATRIX_LEN];
        for i in 0..KEY_SLOTS {
            m[i * 4 + 3] = 0x04;
        }
        m[FN_FIRST * 4..FN_FIRST * 4 + 4].copy_from_slice(&[0x04, 0, 0x01, 0x83]);
        assert_eq!(resolve(&m, FN_FIRST).unwrap(), Entry::Media(0x0183));
        assert!(resolve(&m, FN_FIRST + FN_COUNT).is_err());
        let out = with_media(&m, FN_FIRST, 0xCD).unwrap();
        assert_eq!(&out[FN_FIRST * 4..FN_FIRST * 4 + 4], &[0x04, 0, 0x00, 0xCD]);
        let out = with_key(&m, FN_FIRST, 0x04).unwrap();
        assert_eq!(&out[FN_FIRST * 4..FN_FIRST * 4 + 4], &[0x00, 0, 0, 0x04]);
    }

    /// Trecho da leitura real do teclado (10/12/2026): entrada 0 indireta para a extra 13 (esc).
    fn real() -> Vec<u8> {
        let mut m = vec![0u8; KEY_MATRIX_LEN];
        let mut set = |i: usize, e: [u8; 4]| m[i * 4..i * 4 + 4].copy_from_slice(&e);
        for i in 0..KEY_SLOTS {
            set(i, [0, 0, 0, 0x04]); // enche de "a" para passar da checagem de matriz vazia
        }
        set(0, [2, 0, 0, 13]);
        set(KEY_SLOTS + 13, [0, 0, 0, 0x29]);
        set(1, [0, 0, 0, 0x35]);
        set(4, [6, 0, 0, 0xE1]);
        set(KEY_SLOTS + 49, [4, 0, 0, 0xEA]);
        set(5, [2, 0, 0, 49]); // tecla que aponta para mídia
        set(6, [0x0E, 0, 0, 1]);
        m
    }

    #[test]
    fn decodes_each_entry_kind_and_follows_indirection() {
        let m = real();
        assert_eq!(resolve(&m, 0).unwrap(), Entry::Key(0x29));
        assert_eq!(describe(resolve(&m, 0).unwrap()), "esc");
        assert_eq!(resolve(&m, 1).unwrap(), Entry::Key(0x35));
        assert_eq!(resolve(&m, 4).unwrap(), Entry::Modifier(0xE1));
        assert_eq!(resolve(&m, 5).unwrap(), Entry::Media(0xEA));
        assert!(matches!(
            resolve(&m, 6).unwrap(),
            Entry::Function { kind: 0x0E, .. }
        ));
        assert!(resolve(&m, KEY_SLOTS).is_err());
    }

    #[test]
    fn with_macro_points_a_key_at_a_buffer_and_can_be_swapped_back() {
        let m = real();
        let out = with_macro(&m, 1, 4, MacroMode::UntilReleased).unwrap();
        assert_eq!(&out[4..8], &[0x10, 0, 4, 4]);
        assert_eq!(describe(resolve(&out, 1).unwrap()), "macro:5");
        assert_eq!(
            &with_macro(&m, 1, 0, MacroMode::Count).unwrap()[4..8],
            &[0x10, 0, 1, 0]
        );
        assert_eq!(
            &with_macro(&m, 1, 31, MacroMode::UntilPressed).unwrap()[4..8],
            &[0x10, 0, 2, 31]
        );
        // Volta para tecla comum e para mídia.
        assert_eq!(&with_key(&out, 1, 0x35).unwrap()[4..8], &[0, 0, 0, 0x35]);
        assert_eq!(
            &with_media(&out, 1, 0x00CD).unwrap()[4..8],
            &[4, 0, 0, 0xCD]
        );
        assert!(with_macro(&m, 1, 32, MacroMode::Count).is_err());
        assert!(
            with_macro(&m, 6, 0, MacroMode::Count).is_err(),
            "função do teclado"
        );
    }

    #[test]
    fn names_round_trip() {
        assert_eq!(KEY_NAMES.len(), (KEY_NAMED_LAST - KEY_FIRST) as usize + 1);
        for usage in (KEY_FIRST..=KEY_LAST).chain(MODIFIER_FIRST..=MODIFIER_LAST) {
            let name = usage_name(usage).unwrap();
            assert_eq!(parse_usage(name).unwrap(), usage, "{name}");
        }
        assert_eq!(parse_usage("F5").unwrap(), 0x3E);
        assert_eq!(parse_usage("0x1d").unwrap(), 0x1D);
        assert_eq!(parse_usage("29").unwrap(), 29);
        assert!(parse_usage("0x01").is_err());
        assert!(parse_usage("banana").is_err());
    }

    #[test]
    fn with_key_changes_only_the_four_bytes_of_the_slot() {
        let m = real();
        let out = with_key(&m, 1, 0x1D).unwrap();
        assert_eq!(&out[4..8], &[0, 0, 0, 0x1D]);
        assert_eq!(out[..4], m[..4]);
        assert_eq!(out[8..], m[8..]);
        // Indireta: muda a entrada extra, não a entrada da tecla.
        let out = with_key(&m, 0, 0x04).unwrap();
        assert_eq!(out[..4], m[..4]);
        assert_eq!(
            &out[(KEY_SLOTS + 13) * 4..(KEY_SLOTS + 13) * 4 + 4],
            &[0, 0, 0, 4]
        );
        // Modificador vira tipo 06.
        let out = with_key(&m, 1, 0xE0).unwrap();
        assert_eq!(&out[4..8], &[6, 0, 0, 0xE0]);
    }

    #[test]
    fn with_key_refuses_media_functions_and_bad_input() {
        let m = real();
        assert!(with_key(&m, 6, 0x04).is_err(), "função do teclado");
        assert!(with_key(&m, KEY_SLOTS, 0x04).is_err());
        assert!(with_key(&m, 1, 0x01).is_err());
        assert!(with_key(&m, 1, 0x70).is_err());
        assert!(with_key(&vec![0u8; KEY_MATRIX_LEN], 1, 0x04).is_err());
        assert!(with_key(&m[..100], 1, 0x04).is_err());
    }

    #[test]
    fn with_media_writes_a_media_entry_and_media_can_be_swapped_back() {
        let m = real();
        let out = with_media(&m, 1, 0x00CD).unwrap();
        assert_eq!(&out[4..8], &[4, 0, 0x00, 0xCD]);
        assert_eq!(out[..4], m[..4]);
        assert_eq!(out[8..], m[8..]);
        assert_eq!(describe(resolve(&out, 1).unwrap()), "media:play");
        // Indireta: a entrada extra muda.
        let out = with_media(&m, 0, 0x0183).unwrap();
        assert_eq!(
            &out[(KEY_SLOTS + 13) * 4..(KEY_SLOTS + 13) * 4 + 4],
            &[4, 0, 0x01, 0x83]
        );
        // Volta de mídia para tecla comum e de mídia para outra mídia.
        let back = with_key(&with_media(&m, 1, 0x00CD).unwrap(), 1, 0x35).unwrap();
        assert_eq!(&back[4..8], &[0, 0, 0, 0x35]);
        let other = with_media(&with_media(&m, 1, 0x00CD).unwrap(), 1, 0x00E2).unwrap();
        assert_eq!(&other[4..8], &[4, 0, 0x00, 0xE2]);
        // Mídia que já estava no teclado (a entrada 5 aponta para a extra 49).
        assert!(with_media(&m, 5, 0x00B6).is_ok());
    }

    #[test]
    fn with_media_refuses_functions_unknown_usage_and_bad_input() {
        let m = real();
        assert!(with_media(&m, 6, 0x00CD).is_err(), "função do teclado");
        assert!(with_media(&m, 1, 0x1234).is_err(), "uso fora da tabela");
        assert!(with_media(&m, KEY_SLOTS, 0x00CD).is_err());
        assert!(with_media(&vec![0u8; KEY_MATRIX_LEN], 1, 0x00CD).is_err());
        assert!(with_media(&m[..100], 1, 0x00CD).is_err());
    }

    #[test]
    fn media_names_round_trip() {
        for (usage, name) in MEDIA {
            assert_eq!(media_name(*usage), Some(*name));
            assert_eq!(parse_media(name), Some(*usage));
        }
        assert_eq!(parse_media("PLAY"), Some(0x00CD));
        assert_eq!(parse_media("nada"), None);
    }

    #[test]
    fn a_zeroed_read_is_not_a_valid_matrix() {
        assert!(check_matrix_block(&vec![0u8; KEY_MATRIX_LEN]).is_err());
        assert!(check_matrix_block(&real()).is_ok());
    }
}
