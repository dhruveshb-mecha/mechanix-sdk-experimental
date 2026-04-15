/// Network module result type.
pub type NetworkResult<T> = std::result::Result<T, NetworkError>;

/// Network-specific errors for future SDK expansion.
#[derive(Debug, thiserror::Error)]
pub enum NetworkError {
    #[error("the network module is not implemented yet")]
    NotImplemented,
}
