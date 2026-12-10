//! Luz do K500-B94 dentro do bloco de perfil (136 bytes, página `0xB6`).
//! Só contas sobre bytes: sem I/O. Origem de cada fato em
//! `docs/work/teclado-k500/RE-FINDINGS.md` (`FUN_0040d260` e `Cfg.ini`).

use salamandra_device::Error;

use crate::PROFILE_LEN;

/// Índice do padrão de luz ativo (1 a 22), igual ao `LedOpt<n>` do `Cfg.ini`.
pub const PATTERN_INDEX: usize = 13;
/// Primeiro byte do par do padrão 1; cada padrão ocupa 2 bytes.
pub const PAIRS_START: usize = 30;
/// Padrões que têm par no perfil (21, jogo, e 22, desligado, não têm).
pub const PAIRED_PATTERNS: u8 = 20;
/// Total de padrões, contando jogo e desligado.
pub const PATTERNS: u8 = 22;

/// `SpeedHW` do `Cfg.ini`: o que o oficial grava. O teclado mostra 0 no mínimo das teclas Fn.
pub const SPEED_RANGE: std::ops::RangeInclusive<u8> = 1..=4;
/// `LightHW` do `Cfg.ini`.
pub const BRIGHTNESS_RANGE: std::ops::RangeInclusive<u8> = 0..=4;
/// Cores da paleta do oficial (7) e o valor de cor aleatória.
pub const COLOR_RANDOM: u8 = 7;

/// Paleta do teclado (conferida a olho no K500-B94, 10/12/2026), do índice 0 ao 7.
pub const COLORS: [(&str, &str); 8] = [
    ("Red", "Vermelho"),
    ("Yellow", "Amarelo"),
    ("Green", "Verde"),
    ("Blue", "Azul"),
    ("Purple", "Roxo"),
    ("Magenta", "Magenta"),
    ("Bluish white", "Branco azulado"),
    ("Random", "Aleatória"),
];

/// O que cada padrão aceita ajustar (`LedOpt<n>` do `Cfg.ini`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capabilities {
    pub speed: bool,
    pub brightness: bool,
    pub direction: bool,
    pub random_color: bool,
    pub color: bool,
}

const fn caps(s: u8, b: u8, d: u8, r: u8, c: u8) -> Capabilities {
    Capabilities {
        speed: s != 0,
        brightness: b != 0,
        direction: d != 0,
        random_color: r != 0,
        color: c != 0,
    }
}

/// `LedOpt1` a `LedOpt22`: velocidade, brilho, direção, cor aleatória, cor.
const MODES: [Capabilities; PATTERNS as usize] = [
    caps(0, 1, 0, 1, 1),
    caps(1, 1, 0, 1, 1),
    caps(1, 1, 0, 0, 0),
    caps(1, 1, 0, 1, 1),
    caps(1, 1, 0, 1, 1),
    caps(1, 1, 0, 0, 0),
    caps(1, 1, 0, 1, 1),
    caps(1, 1, 0, 1, 1),
    caps(1, 1, 0, 1, 1),
    caps(1, 1, 0, 1, 1),
    caps(1, 1, 0, 1, 1),
    caps(1, 1, 0, 1, 1),
    caps(1, 1, 0, 1, 1),
    caps(1, 1, 0, 1, 1),
    caps(1, 1, 0, 0, 0),
    caps(1, 1, 0, 0, 0),
    caps(1, 1, 0, 0, 0),
    caps(1, 1, 0, 1, 1),
    caps(1, 1, 0, 1, 1),
    caps(1, 1, 0, 1, 1),
    caps(0, 0, 0, 0, 0),
    caps(0, 0, 0, 0, 0),
];

/// Ajustes de um padrão, como estão nos dois bytes do par.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PatternSettings {
    /// Índice na paleta (0 a 6) ou [`COLOR_RANDOM`].
    pub color: u8,
    /// Nibble alto do primeiro byte; os modos conhecidos não usam (0).
    pub direction: u8,
    pub speed: u8,
    pub brightness: u8,
}

/// Nomes dos 22 padrões (inglês, português do Brasil). São nomes nossos, por
/// sinônimos, conferidos olhando o efeito no teclado; não copiam o texto do oficial.
const NAMES: [(&str, &str); PATTERNS as usize] = [
    ("Steady", "Fixo"),
    ("Pulse", "Pulsante"),
    ("Spectrum", "Espectro"),
    ("Dash", "Disparo"),
    ("Droplets", "Gotas"),
    ("Color wheel", "Roda de cores"),
    ("Glimmer ripples", "Ondas cintilantes"),
    ("Starlight", "Luz de estrelas"),
    ("Vanishing shade", "Sombra que some"),
    ("Classic serpent", "Serpente clássica"),
    ("Neon flow", "Fluxo neon"),
    ("Keypress glow", "Brilho ao tocar"),
    ("Sine wave", "Onda senoidal"),
    ("Sweep", "Varredura"),
    ("Pinwheel", "Cata-vento"),
    ("Rainbow cascade", "Cascata colorida"),
    ("Bloom", "Floração"),
    ("Cyclone", "Ciclone"),
    ("Clash", "Choque"),
    ("Flawless", "Impecável"),
    ("Gaming", "Modo de jogo"),
    ("Off", "Desligado"),
];

/// Nome do padrão em inglês e em português do Brasil.
pub fn name(pattern: u8) -> Option<(&'static str, &'static str)> {
    (1..=PATTERNS)
        .contains(&pattern)
        .then(|| NAMES[usize::from(pattern) - 1])
}

pub fn capabilities(pattern: u8) -> Option<Capabilities> {
    (1..=PATTERNS)
        .contains(&pattern)
        .then(|| MODES[usize::from(pattern) - 1])
}

fn pair_at(pattern: u8) -> Result<usize, Error> {
    if (1..=PAIRED_PATTERNS).contains(&pattern) {
        Ok(PAIRS_START + 2 * (usize::from(pattern) - 1))
    } else {
        Err(Error::Invalid(format!(
            "o padrão {pattern} não tem ajustes no perfil (1 a {PAIRED_PATTERNS})"
        )))
    }
}

fn check_block(block: &[u8]) -> Result<(), Error> {
    if block.len() == PROFILE_LEN {
        Ok(())
    } else {
        Err(Error::Invalid(format!(
            "perfil: esperava {PROFILE_LEN} bytes, veio {}",
            block.len()
        )))
    }
}

/// Padrão de luz ativo.
pub fn pattern(block: &[u8]) -> Result<u8, Error> {
    check_block(block)?;
    Ok(block[PATTERN_INDEX])
}

/// Ajustes do padrão `pattern` (1 a 20).
pub fn settings(block: &[u8], pattern: u8) -> Result<PatternSettings, Error> {
    check_block(block)?;
    let at = pair_at(pattern)?;
    Ok(PatternSettings {
        color: block[at] & 0x0F,
        direction: block[at] >> 4,
        speed: block[at + 1] >> 4,
        brightness: block[at + 1] & 0x0F,
    })
}

/// Cópia do bloco com o padrão ativo trocado.
pub fn with_pattern(block: &[u8], pattern: u8) -> Result<Vec<u8>, Error> {
    check_block(block)?;
    if !(1..=PATTERNS).contains(&pattern) {
        return Err(Error::Invalid(format!(
            "padrão {pattern} fora de 1 a {PATTERNS}"
        )));
    }
    let mut out = block.to_vec();
    out[PATTERN_INDEX] = pattern;
    Ok(out)
}

/// Cópia do bloco com velocidade e brilho do padrão trocados. Só aceita o que o
/// oficial grava ([`SPEED_RANGE`], [`BRIGHTNESS_RANGE`]) e o que o padrão suporta.
/// A cor e a direção ficam como estão.
pub fn with_speed_brightness(
    block: &[u8],
    pattern: u8,
    speed: Option<u8>,
    brightness: Option<u8>,
) -> Result<Vec<u8>, Error> {
    check_block(block)?;
    let at = pair_at(pattern)?;
    let can = capabilities(pattern).ok_or_else(|| Error::Invalid("padrão inválido".into()))?;
    let mut value = block[at + 1];
    if let Some(s) = speed {
        if !can.speed {
            return Err(Error::Invalid(format!(
                "o padrão {pattern} não tem velocidade"
            )));
        }
        if !SPEED_RANGE.contains(&s) {
            return Err(Error::Invalid(format!("velocidade {s} fora de 1 a 4")));
        }
        value = (value & 0x0F) | (s << 4);
    }
    if let Some(b) = brightness {
        if !can.brightness {
            return Err(Error::Invalid(format!("o padrão {pattern} não tem brilho")));
        }
        if !BRIGHTNESS_RANGE.contains(&b) {
            return Err(Error::Invalid(format!("brilho {b} fora de 0 a 4")));
        }
        value = (value & 0xF0) | b;
    }
    let mut out = block.to_vec();
    out[at + 1] = value;
    Ok(out)
}

/// Cópia do bloco com a cor do padrão trocada: 0 a 6 (paleta) ou [`COLOR_RANDOM`].
/// Só vale em padrão que tem cor, e a cor aleatória só onde o padrão a aceita.
/// A direção (nibble alto) fica como está.
pub fn with_color(block: &[u8], pattern: u8, color: u8) -> Result<Vec<u8>, Error> {
    check_block(block)?;
    let at = pair_at(pattern)?;
    let can = capabilities(pattern).ok_or_else(|| Error::Invalid("padrão inválido".into()))?;
    if !can.color {
        return Err(Error::Invalid(format!("o padrão {pattern} não tem cor")));
    }
    if color > COLOR_RANDOM {
        return Err(Error::Invalid(format!("cor {color} fora de 0 a 7")));
    }
    if color == COLOR_RANDOM && !can.random_color {
        return Err(Error::Invalid(format!(
            "o padrão {pattern} não aceita cor aleatória"
        )));
    }
    let mut out = block.to_vec();
    out[at] = (out[at] & 0xF0) | color;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Perfil real lido do teclado (10/12/2026), padrão 14 com velocidade 4 e brilho 4.
    fn real() -> Vec<u8> {
        let mut b = vec![0u8; PROFILE_LEN];
        b[PATTERN_INDEX] = 14;
        b[56] = 0x03;
        b[57] = 0x44;
        b[48] = 0x00;
        b[49] = 0x44;
        b
    }

    #[test]
    fn every_pattern_has_a_distinct_name_in_both_languages() {
        let all: Vec<_> = (1..=PATTERNS).map(|p| name(p).unwrap()).collect();
        for (i, a) in all.iter().enumerate() {
            assert!(!a.0.is_empty() && !a.1.is_empty());
            assert!(all[i + 1..].iter().all(|b| a.0 != b.0 && a.1 != b.1));
        }
        assert_eq!(name(12), Some(("Keypress glow", "Brilho ao tocar")));
        assert_eq!(name(0), None);
        assert_eq!(name(23), None);
    }

    #[test]
    fn reads_pattern_speed_and_brightness_from_the_real_bytes() {
        let b = real();
        assert_eq!(pattern(&b).unwrap(), 14);
        let s = settings(&b, 14).unwrap();
        assert_eq!((s.color, s.direction, s.speed, s.brightness), (3, 0, 4, 4));
        // Padrão 10 está nos bytes 48 e 49 (visto no teclado).
        assert_eq!(settings(&b, 10).unwrap().speed, 4);
    }

    #[test]
    fn matches_what_the_keyboard_showed_when_changing_brightness_and_speed() {
        // Brilho mínimo (03 -> 00), máximo (00 -> 04), velocidade máxima (04 -> 44).
        let mut b = real();
        b[57] = 0x03; // velocidade 0, brilho 3, como antes do teste
        let min = with_speed_brightness(&b, 14, None, Some(0)).unwrap();
        assert_eq!(min[57], 0x00);
        let max = with_speed_brightness(&min, 14, None, Some(4)).unwrap();
        assert_eq!(max[57], 0x04);
        let fast = with_speed_brightness(&max, 14, Some(4), None).unwrap();
        assert_eq!(fast[57], 0x44);
    }

    #[test]
    fn rejects_values_the_official_app_never_writes() {
        let b = real();
        assert!(with_speed_brightness(&b, 14, Some(0), None).is_err());
        assert!(with_speed_brightness(&b, 14, Some(5), None).is_err());
        assert!(with_speed_brightness(&b, 14, None, Some(5)).is_err());
        assert!(with_speed_brightness(&b, 21, None, Some(1)).is_err());
        // Modo 1 (fixo) não tem velocidade.
        assert!(with_speed_brightness(&b, 1, Some(2), None).is_err());
        assert!(with_speed_brightness(&b, 1, None, Some(2)).is_ok());
        assert!(with_pattern(&b, 23).is_err());
        assert!(with_pattern(&b[..10], 3).is_err());
    }

    #[test]
    fn changing_one_setting_leaves_every_other_byte_alone() {
        let b = real();
        let out = with_speed_brightness(&b, 14, Some(2), None).unwrap();
        let diff: Vec<_> = (0..b.len()).filter(|i| b[*i] != out[*i]).collect();
        assert_eq!(diff, vec![57]);
        assert_eq!(out[57], 0x24);
    }

    #[test]
    fn every_paired_pattern_has_a_distinct_pair_inside_the_pair_area() {
        let ends: Vec<usize> = (1..=PAIRED_PATTERNS)
            .map(|p| pair_at(p).unwrap() + 1)
            .collect();
        assert_eq!(*ends.first().unwrap(), 31);
        assert_eq!(*ends.last().unwrap(), 69);
        assert!(pair_at(0).is_err() && pair_at(21).is_err());
    }

    #[test]
    fn color_changes_only_the_low_nibble_and_respects_the_pattern() {
        let mut b = real();
        b[56] = 0x13; // cor 3, direção 1 (não existe no oficial, mas não pode sumir)
        let out = with_color(&b, 14, 5).unwrap();
        assert_eq!(out[56], 0x15);
        assert_eq!(out[57], b[57]);
        assert!(with_color(&b, 14, 8).is_err());
        assert!(with_color(&b, 3, 1).is_err(), "padrão 3 não tem cor");
        assert!(with_color(&b, 21, 1).is_err(), "padrão 21 não tem par");
    }
}
