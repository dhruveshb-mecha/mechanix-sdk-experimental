//! Mechanix SDK entrypoint.
//!
//! The SDK exposes stable, application-facing modules while keeping
//! system-specific integration details behind internal backends.

pub mod error;
pub mod modules;
pub mod sdk;

pub use error::{Result, SdkError};
pub use modules::audio::{
    AudioBackend, AudioDevice, AudioDeviceId, AudioDeviceKind, AudioEndpoint, AudioEvent,
    AudioEventListener, AudioManager, AudioState, PipeWireAudioBackend,
};
pub use sdk::MechanixSdk;
