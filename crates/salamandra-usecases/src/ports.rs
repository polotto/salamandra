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
