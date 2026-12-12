//! Protocolo de configuração dos mouses Redragon com chip Holtek (M901-1 `04d9:fc40`,
//! M711 Cobra `04d9:fc30`...). O que muda por modelo está em [`spec`].
//! Sem I/O: o transporte entra pelo trait [`Transport`].

pub mod buttons;
pub mod custom;
pub mod defaults;
pub mod driver;
pub mod events;
pub mod fake;
pub mod keyboard;
pub mod keys;
pub mod layout;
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
pub use mouse::Mouse;
pub use salamandra_device::Transport;
pub use spec::{DeviceSpec, DpiCodec, LedCodec, Status};

pub const VENDOR_ID: u16 = 0x04D9;
/// Interface de configuração (vendor).
pub const USAGE_PAGE: u16 = 0xFFA0;

pub use salamandra_device::Error;
