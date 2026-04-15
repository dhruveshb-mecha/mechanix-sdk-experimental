use crate::modules::{audio::AudioError, bluetooth::BluetoothError, network::NetworkError};

/// Shared SDK result type.
pub type Result<T> = std::result::Result<T, SdkError>;

/// Top-level SDK error used by app consumers.
#[derive(Debug, thiserror::Error)]
pub enum SdkError {
    #[error(transparent)]
    Audio(#[from] AudioError),
    #[error(transparent)]
    Network(#[from] NetworkError),
    #[error(transparent)]
    Bluetooth(#[from] BluetoothError),
}
