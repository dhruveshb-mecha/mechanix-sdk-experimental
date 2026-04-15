/// Bluetooth module result type.
pub type BluetoothResult<T> = std::result::Result<T, BluetoothError>;

/// Bluetooth-specific errors for future SDK expansion.
#[derive(Debug, thiserror::Error)]
pub enum BluetoothError {
    #[error("the bluetooth module is not implemented yet")]
    NotImplemented,
}
