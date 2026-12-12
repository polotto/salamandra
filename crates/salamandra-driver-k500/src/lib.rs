//! Teclado Machenike K500-B94 (`258a:0049`, chip Sino Wealth).
//!
//! Protocolo do software oficial (`KeyboardDrv.exe`, modelo "K500-B94 Wired Keyboard"),
//! todo por Feature Report na interface vendor (usage page `0xFF00`):
//! - report `05`: comando curto (consulta);
//! - report `06`: dados, `0x407` bytes depois do ID (envio e resposta).
//!
//! Cada fato cita a função de origem (endereços do `KeyboardDrv.exe`). Detalhes em
//! `docs/work/teclado-k500/RE-FINDINGS.md`.
//!
//! Esta camada ainda não tem transporte HID nem CLI: só a API sobre [`Transport`].
//! As funções `*_report` de gravação só montam o pacote e recusam páginas que o
//! oficial não usa. Nada grava no teclado até haver teste no físico.
//! Sem retentativa: o oficial tenta 3 vezes com `Sleep(200)` (`FUN_004452a0`), o que
//! entra junto com o transporte real.

use salamandra_device::{Error, Transport};
use std::time::Duration;

pub const VENDOR_ID: u16 = 0x258A;
pub const PRODUCT_ID: u16 = 0x0049;
/// Interface de configuração do teclado (`FUN_00444ed0` abre `0xFF00`).
pub const USAGE_PAGE: u16 = 0xFF00;

/// Assinatura do modelo (`PSD=2,0,0,0,0,28` no `Cfg.ini`, conferida em `FUN_00444ed0`).
pub const SIGNATURE: [u8; 6] = [2, 0, 0, 0, 0, 28];

/// Resposta vista no K500-B94 real (macOS, 10/12/2026): `05 01 02 00 00 00`. O report 5 tem
/// 6 bytes (ID e 5), então a assinatura vem sem o último byte do `Cfg.ini`.
pub const OBSERVED_SIGNATURE: [u8; 6] = [1, 2, 0, 0, 0, 0];

/// Report de comando curto (`FUN_004454d0`: `05 81 ...`).
pub const REPORT_COMMAND: u8 = 0x05;
/// Report de dados (`FUN_004452a0`, `FUN_00445210`).
pub const REPORT_DATA: u8 = 0x06;
/// Bytes depois do report ID no report de dados (`HidD_SetFeature(..., 0x408)`).
pub const DATA_PAYLOAD: usize = 0x407;
/// Cabeçalho dentro do payload: 7 bytes, dados a partir do offset 7. A matriz de teclas
/// usa `cmd page 00 40 00 00 00` (`FUN_004458e0`); o perfil usa `cmd page` e zeros
/// (`FUN_00445600`).
pub const HEADER_LEN: usize = 7;

/// Consulta a assinatura (`FUN_004454d0`).
pub const CMD_SIGNATURE: u8 = 0x81;
/// Lê o bloco de perfil (136 bytes) da página informada (`FUN_00445700`).
pub const CMD_READ_PROFILE: u8 = 0x83;
/// Lê a matriz de teclas (1024 bytes) (`FUN_00445a00`).
pub const CMD_READ_KEYS: u8 = 0x84;
/// Grava o bloco de perfil (`FUN_00445600`).
pub const CMD_WRITE_PROFILE: u8 = 0x03;
/// Grava a matriz de teclas (`FUN_004458e0`).
pub const CMD_WRITE_KEYS: u8 = 0x04;
/// Grava uma página do modo jogo: `09 page 00 40 00 00 00` + 1024 bytes.
pub const CMD_WRITE_GAME: u8 = 0x09;
/// Grava uma página de macros (`FUN_00445c00`): `05 page 00 40 00 00 00` + 1024 bytes.
pub const CMD_WRITE_MACROS: u8 = 0x05;

pub mod game;
/// Páginas padrão do oficial (`GetPrivateProfileIntW`, defaults de `ProAddr`,
/// `RgbTabAddr`, `GameAddr`, `KeyAddr`; o `Cfg.ini` do K500-B94 não os sobrescreve).
pub mod keys;
pub mod layout;
pub mod led;
pub mod macros;

pub mod page {
    pub const PROFILE: u8 = 0xB6;
    pub const RGB_TABLE: u8 = 0xB8;
    pub const GAME: u8 = 0xBC;
    /// Segunda página do modo jogo (`GameAddr + 4`).
    pub const GAME_2: u8 = 0xC0;
    pub const KEYS: u8 = 0xD4;
    /// Buffers de macro (`FUN_0040d3d0`); a leitura usa o mesmo comando da matriz.
    pub const MACROS: [u8; 4] = [0xDC, 0xE0, 0xE4, 0xE8];
}

/// Bloco de perfil: `0x22` dwords (`FUN_00445700`).
pub const PROFILE_LEN: usize = 0x22 * 4;
/// Matriz de teclas: `0x100` dwords (`FUN_00445a00`), `0x84` teclas de 4 bytes
/// mais entradas extras (`FUN_0040cea0`).
pub const KEY_MATRIX_LEN: usize = 0x100 * 4;
/// Teclas na matriz (`MaxEftKeyIndex=0x84`).
pub const KEY_SLOTS: usize = 0x84;

/// Pausa entre pedir e ler a resposta (`Sleep(0x14)` em `FUN_00445700`).
/// Pausa depois de cada gravação (`Sleep(0x32)` em `FUN_0040d3d0`).
const WRITE_DELAY: Duration = Duration::from_millis(50);
const READ_DELAY: Duration = Duration::from_millis(20);

/// Pedido curto: `05 cmd arg 00 00 00 00` (7 bytes, `FUN_00445700`).
pub fn query_report(cmd: u8, arg: u8) -> [u8; 7] {
    [REPORT_COMMAND, cmd, arg, 0, 0, 0, 0]
}

/// Pedido da assinatura: `05 81` e zeros, 9 bytes (`FUN_004454d0`).
pub fn signature_report() -> [u8; 9] {
    let mut r = [0u8; 9];
    r[0] = REPORT_COMMAND;
    r[1] = CMD_SIGNATURE;
    r
}

/// Grava o bloco de perfil: `06 03 page 00 00 00 00 00` + 136 bytes (`FUN_00445600`).
pub fn write_profile_report(page: u8, block: &[u8]) -> Result<Vec<u8>, Error> {
    check_page(page, page::PROFILE)?;
    check_len("perfil", block, PROFILE_LEN)?;
    let mut r = vec![0u8; 1 + DATA_PAYLOAD];
    r[0] = REPORT_DATA;
    r[1] = CMD_WRITE_PROFILE;
    r[2] = page;
    r[1 + HEADER_LEN..1 + HEADER_LEN + PROFILE_LEN].copy_from_slice(block);
    Ok(r)
}

/// Grava a matriz de teclas: `06 04 page 00 40 00 00 00` + 1024 bytes (`FUN_004458e0`).
pub fn write_keys_report(page: u8, matrix: &[u8]) -> Result<Vec<u8>, Error> {
    check_page(page, page::KEYS)?;
    check_len("matriz de teclas", matrix, KEY_MATRIX_LEN)?;
    let mut r = vec![0u8; 1 + DATA_PAYLOAD];
    r[0] = REPORT_DATA;
    r[1] = CMD_WRITE_KEYS;
    r[2] = page;
    r[4] = 0x40;
    r[1 + HEADER_LEN..1 + HEADER_LEN + KEY_MATRIX_LEN].copy_from_slice(matrix);
    Ok(r)
}

/// Grava uma página do modo jogo: `06 09 page 00 40 00 00 00` + 1024 bytes (`FUN_00445830`).
pub fn write_game_report(page: u8, data: &[u8]) -> Result<Vec<u8>, Error> {
    if page != page::GAME && page != page::GAME_2 {
        return Err(Error::Invalid(format!(
            "página {page:#04X} não é do modo jogo (BC ou C0)"
        )));
    }
    check_len("página do modo jogo", data, KEY_MATRIX_LEN)?;
    let mut r = vec![0u8; 1 + DATA_PAYLOAD];
    r[0] = REPORT_DATA;
    r[1] = CMD_WRITE_GAME;
    r[2] = page;
    r[4] = 0x40;
    r[1 + HEADER_LEN..1 + HEADER_LEN + KEY_MATRIX_LEN].copy_from_slice(data);
    Ok(r)
}

/// Grava uma página de macros (8 buffers de 0x80 bytes): igual à matriz, com o comando `05`.
pub fn write_macros_report(page: u8, data: &[u8]) -> Result<Vec<u8>, Error> {
    if !page::MACROS.contains(&page) {
        return Err(Error::Invalid(format!(
            "página {page:#04X} não é de macro (DC, E0, E4 ou E8)"
        )));
    }
    check_len("página de macros", data, KEY_MATRIX_LEN)?;
    let mut r = vec![0u8; 1 + DATA_PAYLOAD];
    r[0] = REPORT_DATA;
    r[1] = CMD_WRITE_MACROS;
    r[2] = page;
    r[4] = 0x40;
    r[1 + HEADER_LEN..1 + HEADER_LEN + KEY_MATRIX_LEN].copy_from_slice(data);
    Ok(r)
}

/// Só as páginas que o oficial usa (`docs/work/teclado-k500/RE-FINDINGS.md`).
fn check_page(page: u8, allowed: u8) -> Result<(), Error> {
    if page == allowed {
        Ok(())
    } else {
        Err(Error::Invalid(format!(
            "página {page:#04X} não é usada pelo oficial aqui (esperava {allowed:#04X})"
        )))
    }
}

fn check_len(what: &str, data: &[u8], want: usize) -> Result<(), Error> {
    if data.len() == want {
        Ok(())
    } else {
        Err(Error::Invalid(format!(
            "{what}: esperava {want} bytes, veio {}",
            data.len()
        )))
    }
}

/// Teclado K500-B94 sobre um [`Transport`].
pub struct Keyboard<T: Transport> {
    transport: T,
    pub read_delay: Duration,
}

impl<T: Transport> Keyboard<T> {
    pub fn new(transport: T) -> Self {
        Self {
            transport,
            read_delay: READ_DELAY,
        }
    }

    pub fn transport(&self) -> &T {
        &self.transport
    }

    /// Lê os 6 bytes de assinatura e confere com [`SIGNATURE`].
    pub fn signature(&mut self) -> Result<[u8; 6], Error> {
        self.transport.set_feature(&signature_report())?;
        std::thread::sleep(self.read_delay);
        let r = self.transport.get_feature(REPORT_COMMAND, 7)?;
        // O descritor do teclado declara o report 5 com 6 bytes (ID e 5 de dados), então o
        // macOS devolve só isso; sobra zero à direita.
        if r.len() < 6 || r[0] != REPORT_COMMAND {
            return Err(Error::BadResponse(r));
        }
        let mut sig = [0u8; 6];
        let n = (r.len() - 1).min(6);
        sig[..n].copy_from_slice(&r[1..1 + n]);
        Ok(sig)
    }

    /// `true` se a assinatura é a do K500-B94.
    pub fn is_k500(&mut self) -> Result<bool, Error> {
        let sig = self.signature()?;
        Ok(sig == SIGNATURE || sig == OBSERVED_SIGNATURE)
    }

    /// Bloco de perfil de 136 bytes da página (normalmente [`page::PROFILE`]).
    pub fn read_profile(&mut self, page: u8) -> Result<Vec<u8>, Error> {
        check_page(page, page::PROFILE)?;
        self.read_page(CMD_READ_PROFILE, page, PROFILE_LEN)
    }

    /// Matriz de teclas de 1024 bytes da página (normalmente [`page::KEYS`]).
    pub fn read_keys(&mut self, page: u8) -> Result<Vec<u8>, Error> {
        check_page(page, page::KEYS)?;
        self.read_page(CMD_READ_KEYS, page, KEY_MATRIX_LEN)
    }

    /// Página de macros de 1024 bytes (só leitura; `page::MACROS`). Experimental: o oficial
    /// só grava esses buffers, então a leitura pode devolver zeros.
    pub fn read_macro_page(&mut self, page: u8) -> Result<Vec<u8>, Error> {
        if !page::MACROS.contains(&page) {
            return Err(Error::Invalid(format!(
                "página {page:#04X} não é de macro (DC, E0, E4 ou E8)"
            )));
        }
        self.read_page(CMD_READ_KEYS, page, KEY_MATRIX_LEN)
    }

    /// Grava as cores por tecla dos 5 modos de jogo (Fn + 1 a 5). O teclado não permite ler o que
    /// havia antes nem conferir depois: o efeito só se vê no teclado.
    pub fn set_game_light(&mut self, groups: &[Vec<game::Rgb>]) -> Result<(), Error> {
        let pages = game::pages(&game::encode(groups)?)?;
        if !self.is_k500()? {
            return Err(Error::Invalid("não é um K500-B94; nada foi gravado".into()));
        }
        for (page, data) in [page::GAME, page::GAME_2].into_iter().zip(pages.iter()) {
            self.transport
                .set_feature(&write_game_report(page, data)?)?;
            std::thread::sleep(WRITE_DELAY);
        }
        Ok(())
    }

    /// Regrava uma página de macros salva antes (`k500 dump`). Recusa página zerada.
    pub fn restore_macro_page(&mut self, page: u8, data: &[u8]) -> Result<(), Error> {
        let report = write_macros_report(page, data)?;
        if data.iter().all(|b| *b == 0) {
            return Err(Error::Invalid(
                "página de macros zerada; nada foi gravado".into(),
            ));
        }
        if !self.is_k500()? {
            return Err(Error::Invalid("não é um K500-B94; nada foi gravado".into()));
        }
        self.transport.set_feature(&report)?;
        std::thread::sleep(WRITE_DELAY);
        if self.read_macro_page(page)? != data {
            return Err(Error::Invalid(
                "o teclado não ficou como o gravado; tente de novo".into(),
            ));
        }
        Ok(())
    }

    /// Grava a macro no buffer `buffer` (0 a 31): lê a página (duas leituras iguais, não zerada),
    /// troca só os 0x80 bytes do buffer, grava a página inteira e confere a releitura.
    /// Devolve o conteúdo anterior do buffer.
    pub fn set_macro(
        &mut self,
        buffer: usize,
        new: &macros::Macro,
    ) -> Result<[u8; macros::BUFFER_LEN], Error> {
        if buffer >= macros::BUFFER_COUNT {
            return Err(Error::Invalid(format!(
                "buffer de macro {buffer} fora de 0 a 31"
            )));
        }
        let encoded = macros::encode(new)?;
        if !self.is_k500()? {
            return Err(Error::Invalid("não é um K500-B94; nada foi gravado".into()));
        }
        let per_page = KEY_MATRIX_LEN / macros::BUFFER_LEN;
        let page = page::MACROS[buffer / per_page];
        let at = (buffer % per_page) * macros::BUFFER_LEN;
        let before = self.read_macro_page(page)?;
        if before.iter().all(|b| *b == 0) {
            return Err(Error::Invalid(
                "a página de macros veio zerada (leitura incompleta?); nada foi gravado".into(),
            ));
        }
        if self.read_macro_page(page)? != before {
            return Err(Error::Invalid(
                "a página de macros mudou entre duas leituras; tente de novo".into(),
            ));
        }
        let mut page_data = before.clone();
        page_data[at..at + macros::BUFFER_LEN].copy_from_slice(&encoded);
        self.transport
            .set_feature(&write_macros_report(page, &page_data)?)?;
        std::thread::sleep(WRITE_DELAY);
        if self.read_macro_page(page)? != page_data {
            return Err(Error::Invalid(
                "o teclado não ficou como o gravado; restaure com k500 restore-macros <pasta do dump>".into(),
            ));
        }
        let mut old = [0u8; macros::BUFFER_LEN];
        old.copy_from_slice(&before[at..at + macros::BUFFER_LEN]);
        Ok(old)
    }

    /// Grava o bloco de perfil (136 bytes). Pausa depois, como o oficial (`Sleep`).
    pub fn write_profile(&mut self, page: u8, block: &[u8]) -> Result<(), Error> {
        self.transport
            .set_feature(&write_profile_report(page, block)?)?;
        std::thread::sleep(WRITE_DELAY);
        Ok(())
    }

    /// Grava a matriz de teclas (1024 bytes). Pausa depois, como o oficial (`Sleep`).
    pub fn write_keys(&mut self, page: u8, matrix: &[u8]) -> Result<(), Error> {
        self.transport
            .set_feature(&write_keys_report(page, matrix)?)?;
        std::thread::sleep(WRITE_DELAY);
        Ok(())
    }

    /// Lê a matriz com as proteções (K500, matriz plausível, duas leituras iguais), deixa
    /// `change` montar a nova, grava e confere a releitura. Devolve a matriz de antes.
    pub fn update_keys(
        &mut self,
        change: impl FnOnce(&[u8]) -> Result<Vec<u8>, Error>,
    ) -> Result<Vec<u8>, Error> {
        if !self.is_k500()? {
            return Err(Error::Invalid("não é um K500-B94; nada foi gravado".into()));
        }
        let before = self.read_keys(page::KEYS)?;
        keys::check_matrix_block(&before)?;
        if self.read_keys(page::KEYS)? != before {
            return Err(Error::Invalid(
                "a matriz mudou entre duas leituras; tente de novo".into(),
            ));
        }
        let matrix = change(&before)?;
        keys::check_matrix_block(&matrix)?;
        self.write_keys(page::KEYS, &matrix)?;
        let after = self.read_keys(page::KEYS)?;
        if after != matrix {
            return Err(Error::Invalid(
                "o teclado não ficou como o gravado; restaure com k500 restore-keys <pasta do dump>".into(),
            ));
        }
        Ok(before)
    }

    /// Lê o perfil com as proteções (K500, marca `5A A5`, duas leituras iguais), deixa
    /// `change` montar o novo bloco, grava e confere a releitura. Devolve o bloco de antes.
    pub fn update_profile(
        &mut self,
        change: impl FnOnce(&[u8]) -> Result<Vec<u8>, Error>,
    ) -> Result<Vec<u8>, Error> {
        if !self.is_k500()? {
            return Err(Error::Invalid("não é um K500-B94; nada foi gravado".into()));
        }
        let before = self.read_profile(page::PROFILE)?;
        check_profile_block(&before)?;
        if self.read_profile(page::PROFILE)? != before {
            return Err(Error::Invalid(
                "o perfil mudou entre duas leituras; tente de novo".into(),
            ));
        }
        let block = change(&before)?;
        check_profile_block(&block)?;
        self.write_profile(page::PROFILE, &block)?;
        let after = self.read_profile(page::PROFILE)?;
        if after != block {
            return Err(Error::Invalid(format!(
                "o teclado não ficou como o gravado; restaure com o backup. antes: {}",
                hex(&before)
            )));
        }
        Ok(before)
    }

    /// Troca um byte do perfil: lê, confere, grava o bloco inteiro e lê de novo.
    /// Só vale para teclado K500 com a marca do perfil; depois da gravação, só o
    /// byte pedido pode ter mudado. Devolve o valor que ele tinha antes.
    pub fn set_profile_byte(&mut self, index: usize, value: u8) -> Result<u8, Error> {
        if !self.is_k500()? {
            return Err(Error::Invalid("não é um K500-B94; nada foi gravado".into()));
        }
        let before = self.read_profile(page::PROFILE)?;
        check_profile_block(&before)?;
        // Duas leituras iguais: o teclado não está no meio de uma troca.
        if self.read_profile(page::PROFILE)? != before {
            return Err(Error::Invalid(
                "o perfil mudou entre duas leituras; tente de novo".into(),
            ));
        }
        let Some(old) = before.get(index).copied() else {
            return Err(Error::Invalid(format!(
                "byte {index} fora do perfil (0 a {})",
                PROFILE_LEN - 1
            )));
        };
        let mut block = before.clone();
        block[index] = value;
        self.write_profile(page::PROFILE, &block)?;
        let after = self.read_profile(page::PROFILE)?;
        if after != block {
            return Err(Error::Invalid(format!(
                "o teclado não ficou como o gravado; restaure com o backup. antes: {}",
                hex(&before)
            )));
        }
        Ok(old)
    }

    fn read_page(&mut self, cmd: u8, page: u8, len: usize) -> Result<Vec<u8>, Error> {
        self.transport.set_feature(&query_report(cmd, page))?;
        std::thread::sleep(self.read_delay);
        let r = self.transport.get_feature(REPORT_DATA, 1 + DATA_PAYLOAD)?;
        if r.len() < 1 + HEADER_LEN + len || r[0] != REPORT_DATA || r[1] != cmd {
            return Err(Error::BadResponse(r.into_iter().take(16).collect()));
        }
        Ok(r[1 + HEADER_LEN..1 + HEADER_LEN + len].to_vec())
    }
}

/// Marca `5A A5` do perfil, vista nos bytes 6 e 7 da leitura real.
pub fn check_profile_block(block: &[u8]) -> Result<(), Error> {
    check_len("perfil", block, PROFILE_LEN)?;
    // A marca aparece no começo e perto do fim; uma leitura zerada (o teclado
    // devolve zeros por instantes enquanto muda de padrão) não passa.
    if block[6..8] != [0x5A, 0xA5] || block[129..131] != [0x5A, 0xA5] {
        return Err(Error::Invalid(
            "perfil sem a marca 5A A5 (leitura incompleta?); nada foi gravado".into(),
        ));
    }
    Ok(())
}

/// Texto curto da assinatura, para uso futuro no CLI.
pub fn describe_signature(sig: &[u8; 6]) -> String {
    let verdict = if *sig == SIGNATURE || *sig == OBSERVED_SIGNATURE {
        "K500-B94"
    } else {
        "assinatura desconhecida"
    };
    format!("{} ({verdict})", hex(sig))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Teclado de mentira: guarda as páginas e responde como o oficial espera.
    struct FakeKb {
        signature: [u8; 6],
        profile: Vec<u8>,
        keys: Vec<u8>,
        macros: std::collections::HashMap<u8, Vec<u8>>,
        pending: Vec<u8>,
        sent: Vec<Vec<u8>>,
        echo: Option<u8>,
        bad_signature_id: bool,
    }

    impl FakeKb {
        fn new() -> Self {
            Self {
                signature: SIGNATURE,
                profile: (0..PROFILE_LEN).map(|i| i as u8).collect(),
                keys: (0..KEY_MATRIX_LEN).map(|i| (i * 3) as u8).collect(),
                macros: page::MACROS
                    .iter()
                    .map(|p| {
                        (
                            *p,
                            (0..KEY_MATRIX_LEN).map(|i| (i % 251) as u8 | 1).collect(),
                        )
                    })
                    .collect(),
                pending: vec![],
                sent: vec![],
                echo: None,
                bad_signature_id: false,
            }
        }
    }

    impl Transport for FakeKb {
        fn set_feature(&mut self, report: &[u8]) -> Result<(), Error> {
            self.sent.push(report.to_vec());
            match (report[0], report[1]) {
                (REPORT_COMMAND, CMD_SIGNATURE) => {
                    let id = if self.bad_signature_id {
                        0x09
                    } else {
                        REPORT_COMMAND
                    };
                    self.pending = [&[id][..], &self.signature].concat();
                }
                (REPORT_COMMAND, cmd @ (CMD_READ_PROFILE | CMD_READ_KEYS)) => {
                    let mut r = vec![0u8; 1 + DATA_PAYLOAD];
                    r[0] = REPORT_DATA;
                    r[1] = self.echo.unwrap_or(cmd);
                    r[2] = report[2];
                    let data = if cmd == CMD_READ_PROFILE {
                        &self.profile
                    } else if let Some(m) = self.macros.get(&report[2]) {
                        m
                    } else {
                        &self.keys
                    };
                    r[1 + HEADER_LEN..1 + HEADER_LEN + data.len()].copy_from_slice(data);
                    self.pending = r;
                }
                (REPORT_DATA, CMD_WRITE_KEYS) => {
                    self.keys = report[1 + HEADER_LEN..1 + HEADER_LEN + KEY_MATRIX_LEN].to_vec();
                }
                (REPORT_DATA, CMD_WRITE_MACROS) => {
                    self.macros.insert(
                        report[2],
                        report[1 + HEADER_LEN..1 + HEADER_LEN + KEY_MATRIX_LEN].to_vec(),
                    );
                }
                (REPORT_DATA, CMD_WRITE_PROFILE) => {
                    self.profile = report[1 + HEADER_LEN..1 + HEADER_LEN + PROFILE_LEN].to_vec();
                }
                _ => {}
            }
            Ok(())
        }

        fn get_feature(&mut self, _id: u8, size: usize) -> Result<Vec<u8>, Error> {
            let mut r = self.pending.clone();
            r.resize(size.max(r.len()), 0);
            Ok(r)
        }
    }

    fn keyboard() -> Keyboard<FakeKb> {
        let mut k = Keyboard::new(FakeKb::new());
        k.read_delay = Duration::ZERO;
        k
    }

    #[test]
    fn query_matches_official_bytes() {
        // FUN_00445700: byte 0 = 5, byte 1 = 0x83, byte 2 = página, resto zero, 7 bytes.
        assert_eq!(query_report(0x83, 0xB6), [5, 0x83, 0xB6, 0, 0, 0, 0]);
        assert_eq!(query_report(0x84, 0xD4), [5, 0x84, 0xD4, 0, 0, 0, 0]);
        // FUN_004454d0: `05 81` e 9 bytes no total.
        assert_eq!(signature_report(), [5, 0x81, 0, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn profile_write_has_official_layout() {
        let block = vec![0xAB; PROFILE_LEN];
        let r = write_profile_report(page::PROFILE, &block).unwrap();
        assert_eq!(r.len(), 0x408);
        assert_eq!(&r[..8], &[6, 3, 0xB6, 0, 0, 0, 0, 0]);
        assert_eq!(&r[8..8 + PROFILE_LEN], &block[..]);
        assert!(r[8 + PROFILE_LEN..].iter().all(|&b| b == 0));
    }

    fn marked() -> Keyboard<FakeKb> {
        let mut k = keyboard();
        k.transport.profile[6] = 0x5A;
        k.transport.profile[7] = 0xA5;
        k.transport.profile[129] = 0x5A;
        k.transport.profile[130] = 0xA5;
        k
    }

    #[test]
    fn set_profile_byte_changes_only_that_byte() {
        let mut k = marked();
        let before = k.transport.profile.clone();
        assert_eq!(k.set_profile_byte(13, 0x0C).unwrap(), before[13]);
        let mut want = before;
        want[13] = 0x0C;
        assert_eq!(k.transport.profile, want);
    }

    #[test]
    fn update_profile_writes_only_what_the_led_module_changes() {
        let mut k = marked();
        let before = k.transport.profile.clone();
        k.update_profile(|b| led::with_speed_brightness(b, 14, Some(3), Some(1)))
            .unwrap();
        let diff: Vec<_> = (0..before.len())
            .filter(|i| before[*i] != k.transport.profile[*i])
            .collect();
        assert_eq!(diff, vec![57]);
        assert_eq!(k.transport.profile[57], 0x31);
        // Valor inválido: nada é gravado.
        let writes = k.transport.sent.len();
        assert!(k
            .update_profile(|b| led::with_speed_brightness(b, 14, Some(9), None))
            .is_err());
        assert!(k.transport.sent[writes..]
            .iter()
            .all(|r| r[1] != CMD_WRITE_PROFILE));
    }

    #[test]
    fn set_macro_changes_one_buffer_and_keeps_the_rest_of_the_page() {
        let mut k = keyboard();
        let m = macros::Macro {
            repeat: 2,
            events: vec![
                macros::Event {
                    key: 4,
                    down: true,
                    delay_ms: 10,
                },
                macros::Event {
                    key: 4,
                    down: false,
                    delay_ms: 10,
                },
            ],
        };
        let before = k.transport.macros[&0xE0].clone();
        let other = k.transport.macros[&0xDC].clone();
        let old = k.set_macro(9, &m).unwrap(); // buffer 9 = página E0, posição 1
        assert_eq!(old[..], before[0x80..0x100]);
        let after = &k.transport.macros[&0xE0];
        assert_eq!(after[..0x80], before[..0x80]);
        assert_eq!(after[0x100..], before[0x100..]);
        assert_eq!(&after[0x80..0x88], &[0, 2, 10, 4, 0x8A, 4, 0, 0]);
        // Outras páginas ficam como estavam.
        assert_eq!(k.transport.macros[&0xDC], other);
        let write = k
            .transport
            .sent
            .iter()
            .find(|r| r[1] == CMD_WRITE_MACROS)
            .unwrap();
        assert_eq!(&write[..8], &[6, 5, 0xE0, 0, 0x40, 0, 0, 0]);
    }

    #[test]
    fn set_macro_refuses_bad_input_and_zeroed_pages_without_writing() {
        let m = macros::Macro {
            repeat: 1,
            events: vec![],
        };
        let mut k = keyboard();
        assert!(k.set_macro(32, &m).is_err());
        k.transport.macros.insert(0xDC, vec![0; KEY_MATRIX_LEN]);
        assert!(k.set_macro(0, &m).is_err(), "página zerada");
        let big = macros::Macro {
            repeat: 1,
            events: (0..80)
                .map(|_| macros::Event {
                    key: 4,
                    down: true,
                    delay_ms: 10,
                })
                .collect(),
        };
        assert!(keyboard().set_macro(0, &big).is_err());
        assert!(k.transport.sent.iter().all(|r| r[1] != CMD_WRITE_MACROS));
        assert!(write_macros_report(0xD4, &[0; KEY_MATRIX_LEN]).is_err());
    }

    #[test]
    fn set_profile_byte_refuses_without_the_mark_or_out_of_range() {
        let mut plain = keyboard();
        assert!(plain.set_profile_byte(13, 1).is_err());
        assert!(plain
            .transport
            .sent
            .iter()
            .all(|r| r[1] != CMD_WRITE_PROFILE));
        let mut k = marked();
        assert!(k.set_profile_byte(PROFILE_LEN, 1).is_err());
        assert!(k.transport.sent.iter().all(|r| r[1] != CMD_WRITE_PROFILE));
    }

    #[test]
    fn key_write_has_official_layout() {
        let matrix = vec![0xCD; KEY_MATRIX_LEN];
        let r = write_keys_report(page::KEYS, &matrix).unwrap();
        assert_eq!(r.len(), 0x408);
        assert_eq!(&r[..8], &[6, 4, 0xD4, 0, 0x40, 0, 0, 0]);
        assert_eq!(&r[8..8 + KEY_MATRIX_LEN], &matrix[..]);
    }

    fn with_real_matrix() -> Keyboard<FakeKb> {
        let mut k = keyboard();
        let mut m = vec![0u8; KEY_MATRIX_LEN];
        for i in 0..KEY_SLOTS {
            m[i * 4 + 3] = 0x04 + (i % 20) as u8;
        }
        k.transport.keys = m;
        k
    }

    #[test]
    fn update_keys_writes_one_entry_and_verifies() {
        let mut k = with_real_matrix();
        let before = k.update_keys(|m| keys::with_key(m, 3, 0x1D)).unwrap();
        let now = k.read_keys(page::KEYS).unwrap();
        assert_eq!(&now[12..16], &[0, 0, 0, 0x1D]);
        assert_eq!(now[..12], before[..12]);
        assert_eq!(now[16..], before[16..]);
    }

    #[test]
    fn update_keys_refuses_a_bad_matrix_and_writes_nothing() {
        let mut k = keyboard(); // matriz de teste quase vazia de teclas válidas
        k.transport.keys = vec![0u8; KEY_MATRIX_LEN];
        assert!(k.update_keys(|m| Ok(m.to_vec())).is_err());
        assert!(k.transport.sent.iter().all(|r| r[1] != CMD_WRITE_KEYS));
        let mut k = with_real_matrix();
        assert!(k.update_keys(|m| keys::with_key(m, 500, 4)).is_err());
        assert!(k.transport.sent.iter().all(|r| r[1] != CMD_WRITE_KEYS));
    }

    #[test]
    fn unknown_pages_are_refused() {
        assert!(write_profile_report(0x00, &[0; PROFILE_LEN]).is_err());
        assert!(write_keys_report(page::PROFILE, &[0; KEY_MATRIX_LEN]).is_err());
        let mut k = keyboard();
        assert!(k.read_profile(page::KEYS).is_err());
        assert!(k.read_keys(0x10).is_err());
        assert!(k.transport().sent.is_empty());
    }

    #[test]
    fn write_rejects_wrong_size() {
        assert!(write_profile_report(page::PROFILE, &[0; 10]).is_err());
        assert!(write_keys_report(page::KEYS, &[0; 10]).is_err());
    }

    #[test]
    fn reads_signature_and_pages() {
        let mut k = keyboard();
        assert!(k.is_k500().unwrap());
        let profile = k.read_profile(page::PROFILE).unwrap();
        assert_eq!(profile.len(), PROFILE_LEN);
        assert_eq!(profile[5], 5);
        let keys = k.read_keys(page::KEYS).unwrap();
        assert_eq!(keys.len(), KEY_MATRIX_LEN);
        assert_eq!(keys[2], 6);
        // Só pedidos de leitura saem; nada de gravação.
        assert!(k.transport().sent.iter().all(|r| r[0] == REPORT_COMMAND));
    }

    #[test]
    fn wrong_signature_is_not_a_k500() {
        let mut k = keyboard();
        k.transport.signature = [9, 9, 9, 9, 9, 9];
        assert!(!k.is_k500().unwrap());
    }

    #[test]
    fn wrong_signature_report_id_is_bad_response() {
        let mut k = keyboard();
        k.transport.bad_signature_id = true;
        assert!(matches!(k.signature(), Err(Error::BadResponse(_))));
    }

    #[test]
    fn wrong_echo_is_bad_response() {
        let mut k = keyboard();
        k.transport.echo = Some(0x99);
        assert!(matches!(
            k.read_profile(page::PROFILE),
            Err(Error::BadResponse(_))
        ));
        assert!(matches!(
            k.read_keys(page::KEYS),
            Err(Error::BadResponse(_))
        ));
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

mod driver {
    use super::{PRODUCT_ID, USAGE_PAGE, VENDOR_ID};
    use salamandra_device::{Capability, DeviceInfo, Driver, HidInterface, Kind, Maturity};

    static INFO: DeviceInfo = DeviceInfo {
        driver: "k500",
        model: "k500-b94",
        name: "Machenike K500-B94",
        kind: Kind::Keyboard,
        vendor_id: VENDOR_ID,
        product_id: PRODUCT_ID,
        capabilities: &[
            Capability::Profiles,
            Capability::KeyRemap,
            Capability::Macros,
            Capability::Led,
            Capability::PerKeyLed,
            Capability::GameMode,
            Capability::MusicMode,
        ],
        // Só leitura até a gravação ser comprovada no teclado físico.
        maturity: Maturity::ReadOnly,
    };

    pub struct K500;

    impl Driver for K500 {
        fn id(&self) -> &'static str {
            "k500"
        }

        fn models(&self) -> &'static [DeviceInfo] {
            std::slice::from_ref(&INFO)
        }

        fn probe(&self, i: &HidInterface) -> Option<&'static DeviceInfo> {
            (i.vendor_id == VENDOR_ID && i.product_id == PRODUCT_ID && i.usage_page == USAGE_PAGE)
                .then_some(&INFO)
        }
    }

    /// Instância usada para registrar o driver.
    pub static DRIVER: K500 = K500;
}

pub use driver::{DRIVER, K500};

#[cfg(test)]
mod driver_tests {
    use super::*;
    use salamandra_device::{Driver, HidInterface};

    #[test]
    fn probes_only_the_vendor_interface() {
        let mut i = HidInterface {
            vendor_id: VENDOR_ID,
            product_id: PRODUCT_ID,
            usage_page: USAGE_PAGE,
            usage: 1,
        };
        assert_eq!(DRIVER.probe(&i).map(|m| m.model), Some("k500-b94"));
        i.usage_page = 0x0C;
        assert!(DRIVER.probe(&i).is_none());
    }
}

/// Feature Reports que o descritor declara: `(report ID, bytes contando o ID)`, em ordem
/// de ID. No Windows cada função do teclado é um handle; no macOS o descritor das
/// interfaces junta tudo (1032 bytes no maior, visto no teclado real), então quem
/// escolhe o dispositivo é o ID do report, não o tamanho.
pub fn feature_reports(descriptor: &[u8]) -> Vec<(u8, usize)> {
    let (mut size, mut count) = (0usize, 0usize);
    let mut bits: Vec<(u8, usize)> = Vec::new();
    let mut id = 0u8;
    let mut i = 0;
    while i < descriptor.len() {
        let b = descriptor[i];
        if b == 0xFE {
            // Item longo: o byte seguinte é o tamanho dos dados.
            i += 3 + descriptor.get(i + 1).copied().unwrap_or(0) as usize;
            continue;
        }
        let n = match b & 3 {
            3 => 4,
            k => k as usize,
        };
        let mut value = 0usize;
        for k in 0..n {
            value |= (descriptor.get(i + 1 + k).copied().unwrap_or(0) as usize) << (8 * k);
        }
        match b & 0xFC {
            0x74 => size = value,
            0x94 => count = value,
            0x84 => id = value as u8,
            0xB0 => match bits.iter_mut().find(|(r, _)| *r == id) {
                Some((_, total)) => *total += size * count,
                None => bits.push((id, size * count)),
            },
            _ => {}
        }
        i += 1 + n;
    }
    bits.sort_unstable_by_key(|(r, _)| *r);
    bits.into_iter()
        .map(|(r, b)| (r, b.div_ceil(8) + usize::from(r != 0)))
        .collect()
}

/// Ajusta um report ao tamanho que o descritor declara (contando o ID). Zeros à direita
/// além disso são descartados; dado diferente de zero ali é erro, nunca é cortado. Alguns
/// sistemas (macOS) recusam o envio com tamanho diferente do declarado.
pub fn fit_report(report: &[u8], declared: usize) -> Result<&[u8], Error> {
    if report.len() <= declared {
        return Ok(report);
    }
    if report[declared..].iter().any(|b| *b != 0) {
        return Err(Error::Invalid(format!(
            "o report {} tem {} bytes e o teclado declara {declared}",
            report.first().copied().unwrap_or(0),
            report.len()
        )));
    }
    Ok(&report[..declared])
}

#[cfg(test)]
mod fit_tests {
    use super::*;

    #[test]
    fn drops_only_trailing_zeros() {
        let q = query_report(CMD_READ_PROFILE, 0xB6);
        assert_eq!(fit_report(&q, 6).unwrap(), &q[..6]);
        assert_eq!(fit_report(&signature_report(), 6).unwrap().len(), 6);
    }

    #[test]
    fn refuses_to_cut_data() {
        assert!(fit_report(&[5, 1, 2, 3, 4, 5, 9], 6).is_err());
    }

    #[test]
    fn keeps_a_report_that_already_fits() {
        assert_eq!(fit_report(&[6, 1], 0x408).unwrap(), &[6, 1]);
    }
}

#[cfg(test)]
mod descriptor_tests {
    use super::*;

    /// Um Feature de `payload` bytes com o report ID dado.
    fn collection(id: u8, payload: u16) -> Vec<u8> {
        let mut d = vec![
            0x06, 0x00, 0xFF, 0x09, 0x01, 0xA1, 0x01, 0x85, id, 0x75, 0x08,
        ];
        d.extend([0x96, payload as u8, (payload >> 8) as u8]);
        d.extend([0x09, 0x01, 0xB1, 0x02, 0xC0]);
        d
    }

    #[test]
    fn measures_each_feature_report_with_its_id_byte() {
        assert_eq!(feature_reports(&collection(6, 0x407)), [(6, 0x408)]);
        assert_eq!(feature_reports(&collection(5, 5)), [(5, 6)]);
    }

    #[test]
    fn a_joined_descriptor_lists_every_report() {
        let mut d = collection(8, 0x17D);
        d.extend(collection(5, 5));
        d.extend(collection(6, 0x407));
        assert_eq!(feature_reports(&d), [(5, 6), (6, 0x408), (8, 0x17E)]);
    }

    #[test]
    fn a_descriptor_without_feature_lists_nothing() {
        assert!(feature_reports(&[0x05, 0x01, 0x09, 0x06]).is_empty());
        assert!(feature_reports(&[]).is_empty());
    }
}
