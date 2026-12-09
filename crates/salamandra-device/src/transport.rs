use crate::Error;

/// Canal de Feature Reports. O byte 0 do buffer é o report ID.
pub trait Transport {
    fn set_feature(&mut self, report: &[u8]) -> Result<(), Error>;
    fn get_feature(&mut self, report_id: u8, size: usize) -> Result<Vec<u8>, Error>;

    /// Versão do dispositivo (`bcdDevice`), se o transporte a conhece.
    fn release(&self) -> Option<u16> {
        None
    }
}
