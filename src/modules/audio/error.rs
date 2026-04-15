/// Audio module result type.
pub type AudioResult<T> = std::result::Result<T, AudioError>;

/// Audio-specific errors surfaced to SDK consumers.
#[derive(Debug, thiserror::Error)]
pub enum AudioError {
    #[error("failed to connect to the PipeWire daemon: {message}")]
    ConnectionFailed { message: String },
    #[error("the audio backend is unavailable")]
    BackendUnavailable,
    #[error("the requested audio device was not found: {device_id}")]
    DeviceNotFound { device_id: String },
    #[error("the requested operation is not supported yet: {operation}")]
    UnsupportedOperation { operation: &'static str },
    #[error("invalid volume value {value}; expected a number between 0.0 and 1.0")]
    InvalidVolume { value: f32 },
    #[error("audio control command failed: {message}")]
    CommandFailed { message: String },
    #[error("failed to parse audio backend output: {message}")]
    ParseFailed { message: String },
    #[error("pipewire operation failed: {message}")]
    PipeWire { message: String },
}

impl From<pipewire::Error> for AudioError {
    fn from(error: pipewire::Error) -> Self {
        Self::PipeWire {
            message: error.to_string(),
        }
    }
}
