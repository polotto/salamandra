//! Erro comum a todos os drivers.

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
            Self::NotFound => write!(f, "dispositivo suportado não encontrado"),
            Self::Io(msg) => write!(f, "falha de comunicação: {msg}"),
            Self::BadResponse(r) => write!(f, "resposta inesperada: {}", hex(r)),
            Self::Invalid(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for Error {}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}
