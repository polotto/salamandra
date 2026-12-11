//! Cor por tecla dos modos de jogo (Fn + 1 a 5) do K500-B94.
//!
//! Formato confirmado no teclado real (11/12/2026) e lido de `FUN_0040d3d0`/`FUN_00445830` (oficial):
//! - 5 grupos de cor, um por modo (Fn + 1 a 5; o 4 ficou apagado nos testes);
//! - cada grupo tem 3 planos de `0x7E` bytes (vermelho, verde, azul) e cada byte é a cor da tecla
//!   com aquele número de LED (`Cfg.ini` do oficial, último campo de cada `K<n>`);
//! - os 5 grupos juntos têm `0x762` bytes: os primeiros `0x400` vão na página `0xBC` e o resto na `0xC0`
//!   (comando `09`, mesmo formato da matriz de teclas).
//!
//! O teclado não devolve esses dados, então quem usa precisa guardar as cores.

use salamandra_device::Error;

pub const GROUPS: usize = 5;
/// LEDs por plano.
pub const LEDS: usize = 0x7E;
const GROUP_LEN: usize = 3 * LEDS; // 0x17A
/// Bytes dos 5 grupos (`0x762`).
pub const BUFFER_LEN: usize = GROUPS * GROUP_LEN;

pub type Rgb = [u8; 3];

/// Monta o buffer a partir de `GROUPS` grupos, cada um com até `LEDS` cores (as que faltam ficam apagadas).
pub fn encode(groups: &[Vec<Rgb>]) -> Result<Vec<u8>, Error> {
    if groups.len() != GROUPS {
        return Err(Error::Invalid(format!(
            "esperava {GROUPS} grupos de cor, vieram {}",
            groups.len()
        )));
    }
    let mut out = vec![0u8; BUFFER_LEN];
    for (g, colors) in groups.iter().enumerate() {
        if colors.len() > LEDS {
            return Err(Error::Invalid(format!(
                "grupo {}: {} cores, no máximo {LEDS}",
                g + 1,
                colors.len()
            )));
        }
        for (led, rgb) in colors.iter().enumerate() {
            for (plane, value) in rgb.iter().enumerate() {
                out[g * GROUP_LEN + plane * LEDS + led] = *value;
            }
        }
    }
    Ok(out)
}

/// Divide o buffer nas duas páginas de 1024 bytes (`0xBC` e `0xC0`).
pub fn pages(buffer: &[u8]) -> Result<[Vec<u8>; 2], Error> {
    if buffer.len() != BUFFER_LEN {
        return Err(Error::Invalid(format!(
            "buffer de luz por tecla: esperava {BUFFER_LEN} bytes, veio {}",
            buffer.len()
        )));
    }
    let mut first = buffer[..0x400].to_vec();
    let mut second = buffer[0x400..].to_vec();
    first.resize(0x400, 0);
    second.resize(0x400, 0);
    Ok([first, second])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty() -> Vec<Vec<Rgb>> {
        vec![vec![]; GROUPS]
    }

    #[test]
    fn puts_each_color_in_its_plane_and_group() {
        let mut g = empty();
        g[0] = vec![[1, 2, 3]];
        g[2] = vec![[0, 0, 0], [9, 8, 7]];
        let b = encode(&g).unwrap();
        assert_eq!(b.len(), 0x762);
        assert_eq!((b[0], b[LEDS], b[2 * LEDS]), (1, 2, 3));
        let base = 2 * GROUP_LEN;
        assert_eq!(
            (b[base + 1], b[base + LEDS + 1], b[base + 2 * LEDS + 1]),
            (9, 8, 7)
        );
        assert_eq!(b.iter().filter(|x| **x != 0).count(), 6);
    }

    #[test]
    fn group_stride_matches_the_official_layout() {
        assert_eq!(GROUP_LEN, 0x17A);
        assert_eq!(BUFFER_LEN, 0x762);
    }

    #[test]
    fn splits_into_two_full_pages() {
        let [a, b] = pages(&vec![7u8; BUFFER_LEN]).unwrap();
        assert_eq!((a.len(), b.len()), (0x400, 0x400));
        assert!(a.iter().all(|x| *x == 7));
        assert_eq!(b.iter().filter(|x| **x == 7).count(), BUFFER_LEN - 0x400);
        assert!(pages(&[0; 3]).is_err());
    }

    #[test]
    fn refuses_wrong_shapes() {
        assert!(encode(&[]).is_err());
        let mut g = empty();
        g[1] = vec![[0, 0, 0]; LEDS + 1];
        assert!(encode(&g).is_err());
    }
}
