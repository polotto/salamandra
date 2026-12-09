//! Protocolo de configuração dos mouses Redragon com chip Holtek (M901-1 `04d9:fc40`,
//! M711 Cobra `04d9:fc30`...). O que muda por modelo está em [`spec`].
//! Sem I/O: o transporte entra pelo trait [`Transport`].

pub mod buttons;
pub mod custom;
pub mod defaults;
pub mod events;
pub mod fake;
pub mod k500;
pub mod keyboard;
pub mod keys;
pub mod macros;
pub mod map;
pub mod model;
pub mod mouse;
pub mod packet;
pub mod spec;
pub mod window;

pub use buttons::{ButtonAction, FireTarget, Modifiers, Shortcut, Special};
pub use macros::MacroEvent;
pub use model::{DpiLevel, Led, LedMode, PollingRate, Profile};
pub use mouse::{Mouse, Transport};
pub use spec::{DeviceSpec, DpiCodec, LedCodec, Status};

pub const VENDOR_ID: u16 = 0x04D9;
/// Interface de configuração (vendor).
pub const USAGE_PAGE: u16 = 0xFFA0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    NotFound,
    Io(String),
    BadResponse(Vec<u8>),
    Invalid(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound => write!(f, "mouse Redragon suportado não encontrado"),
            Self::Io(msg) => write!(f, "falha de comunicação: {msg}"),
            Self::BadResponse(r) => write!(f, "resposta inesperada: {}", packet::hex(r)),
            Self::Invalid(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for Error {}
