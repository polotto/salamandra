//! O que os casos de uso precisam de fora. A infraestrutura implementa.

use salamandra_driver_redragon::{DeviceSpec, Error, Mouse, Transport};

pub trait MouseGateway {
    type Link: Transport;

    fn connected(&self) -> Result<Vec<&'static DeviceSpec>, Error>;
    /// Qual modelo abrir, dada a preferência. `None`: o único conectado.
    fn pick(&self, preferred: Option<&str>) -> Option<String>;
    fn open(&self, model: Option<&str>) -> Result<Mouse<Self::Link>, Error>;
}

pub trait Files {
    /// `Ok(None)` quando o arquivo não existe.
    fn read(&self, path: &str) -> Result<Option<String>, Error>;
    fn write(&self, path: &str, text: &str) -> Result<(), Error>;
    /// Caminho de um arquivo de configuração do app.
    fn config_path(&self, name: &str) -> String;
}

/// Monta o novo bloco de perfil a partir do atual.
pub type ProfileChange<'a> = &'a dyn Fn(&[u8]) -> Result<Vec<u8>, Error>;

/// Teclado K500-B94: o bloco de perfil (luz) e a matriz de teclas.
pub trait KeyboardGateway {
    fn read_profile(&self) -> Result<Vec<u8>, Error>;
    /// Lê com as proteções do driver, aplica `change` e grava o resultado conferido.
    fn update_profile(&self, change: ProfileChange) -> Result<(), Error>;
    /// O teclado está ligado? Só olha as interfaces USB, sem abrir nem falar com ele.
    fn connected(&self) -> bool;
    fn read_keys(&self) -> Result<Vec<u8>, Error>;
    /// Igual a [`update_profile`](Self::update_profile), para a matriz de teclas.
    fn update_keys(&self, change: ProfileChange) -> Result<(), Error>;
    /// As 4 páginas de macro (1024 bytes cada), só leitura.
    fn read_macro_pages(&self) -> Result<Vec<Vec<u8>>, Error> {
        Err(Error::Invalid("macros não suportadas".into()))
    }
    /// Grava as cores por tecla dos 5 modos de jogo (Fn + 1 a 5). Não dá para ler nem conferir.
    fn set_game_light(&self, _groups: &[Vec<[u8; 3]>]) -> Result<(), Error> {
        Err(Error::Invalid("luz por tecla não suportada".into()))
    }
    /// Grava a macro no buffer `buffer` (0 a 31), com as proteções do driver.
    fn set_macro(
        &self,
        _buffer: usize,
        _macro_: &salamandra_driver_k500::macros::Macro,
    ) -> Result<(), Error> {
        Err(Error::Invalid("macros não suportadas".into()))
    }
}
