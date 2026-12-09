//! Contrato que cada dispositivo suportado cumpre. Um dispositivo novo é um crate
//! `salamandra-driver-*` que implementa [`Driver`] e entra na lista de
//! [`Registry`] no ponto de montagem (CLI, MCP, app). Tirar o crate da lista tira o
//! dispositivo, sem mexer no resto. Este crate não faz I/O e não conhece nenhum modelo.

mod error;
mod registry;
mod transport;

pub use error::Error;
pub use registry::{Registry, UnknownDriver};
pub use transport::Transport;

/// Tipo de aparelho. A interface usa para escolher ícone e agrupar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Mouse,
    Keyboard,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mouse => "mouse",
            Self::Keyboard => "keyboard",
        }
    }
}

/// O que um dispositivo sabe fazer. A interface mostra só os painéis das
/// capacidades que o modelo declara.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    Profiles,
    Dpi,
    PollingRate,
    ButtonRemap,
    KeyRemap,
    Macros,
    Led,
    PerKeyLed,
    GameMode,
    MusicMode,
}

impl Capability {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Profiles => "profiles",
            Self::Dpi => "dpi",
            Self::PollingRate => "polling-rate",
            Self::ButtonRemap => "button-remap",
            Self::KeyRemap => "key-remap",
            Self::Macros => "macros",
            Self::Led => "led",
            Self::PerKeyLed => "per-key-led",
            Self::GameMode => "game-mode",
            Self::MusicMode => "music-mode",
        }
    }
}

/// Se o modelo já foi comprovado no aparelho físico.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Maturity {
    /// Testado no aparelho físico pelo autor.
    Tested,
    /// Mapeado a partir do software oficial, nunca comprovado no aparelho.
    Untested,
    /// Só leitura: nada é gravado no aparelho.
    ReadOnly,
}

/// Uma interface HID como o sistema a enxerga. O driver decide se é a dele.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HidInterface {
    pub vendor_id: u16,
    pub product_id: u16,
    pub usage_page: u16,
    pub usage: u16,
}

/// Um modelo que um driver sabe atender.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceInfo {
    /// Driver dono do modelo (`Driver::id`).
    pub driver: &'static str,
    /// Identificador estável do modelo, usado em `--model` e nos arquivos de backup.
    pub model: &'static str,
    pub name: &'static str,
    pub kind: Kind,
    pub vendor_id: u16,
    pub product_id: u16,
    pub capabilities: &'static [Capability],
    pub maturity: Maturity,
}

impl DeviceInfo {
    pub fn has(&self, capability: Capability) -> bool {
        self.capabilities.contains(&capability)
    }
}

/// Um conjunto de modelos com o mesmo protocolo. Cada crate de driver expõe uma
/// constante que implementa este trait.
pub trait Driver: Sync {
    /// Identificador estável do driver (`redragon`, `k500`).
    fn id(&self) -> &'static str;
    /// Todos os modelos que o driver atende.
    fn models(&self) -> &'static [DeviceInfo];
    /// A interface é a de configuração de algum modelo do driver? Quando sim,
    /// devolve o modelo.
    fn probe(&self, interface: &HidInterface) -> Option<&'static DeviceInfo>;
}
