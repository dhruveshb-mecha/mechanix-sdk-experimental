mod backend;
mod error;
mod events;
mod pipewire;
mod types;

pub use backend::AudioBackend;
pub use error::{AudioError, AudioResult};
pub use events::{AudioEvent, AudioEventListener};
pub use pipewire::PipeWireAudioBackend;
pub use types::{AudioDevice, AudioDeviceId, AudioDeviceKind, AudioEndpoint, AudioState};

/// Application-facing audio facade.
#[derive(Debug)]
pub struct AudioManager<B: AudioBackend = PipeWireAudioBackend> {
    backend: B,
}

impl AudioManager<PipeWireAudioBackend> {
    /// Creates the default audio manager backed by PipeWire.
    pub fn new() -> AudioResult<Self> {
        Ok(Self {
            backend: PipeWireAudioBackend::connect()?,
        })
    }
}

impl<B: AudioBackend> AudioManager<B> {
    /// Builds an audio manager with a custom backend.
    pub fn with_backend(backend: B) -> Self {
        Self { backend }
    }

    /// Returns the active backend name.
    pub fn backend_name(&self) -> &'static str {
        self.backend.backend_name()
    }

    /// Verifies that the audio backend is reachable.
    pub fn health_check(&self) -> AudioResult<()> {
        self.backend.health_check()
    }

    /// Lists both input and output audio devices.
    pub fn list_devices(&self) -> AudioResult<Vec<AudioDevice>> {
        self.backend.list_devices()
    }

    /// Returns a device by SDK device id.
    pub fn get_device(&self, device_id: &str) -> AudioResult<AudioDevice> {
        self.backend.get_device(device_id)
    }

    /// Lists output-capable audio devices.
    pub fn list_output_devices(&self) -> AudioResult<Vec<AudioDevice>> {
        self.backend.list_output_devices()
    }

    /// Lists input-capable audio devices.
    pub fn list_input_devices(&self) -> AudioResult<Vec<AudioDevice>> {
        self.backend.list_input_devices()
    }

    /// Returns the current audio state snapshot.
    pub fn state(&self) -> AudioResult<AudioState> {
        self.backend.state()
    }

    /// Returns the default output device if available.
    pub fn default_output_device(&self) -> AudioResult<Option<AudioDevice>> {
        self.backend.default_output_device()
    }

    /// Returns the default input device if available.
    pub fn default_input_device(&self) -> AudioResult<Option<AudioDevice>> {
        self.backend.default_input_device()
    }

    /// Sets the default input or output device by device id.
    pub fn set_default_device(&self, device_id: &AudioDeviceId) -> AudioResult<()> {
        self.backend.set_default_device(device_id)
    }

    /// Subscribes to live audio events from the backend.
    pub fn subscribe(&self) -> AudioResult<AudioEventListener> {
        self.backend.subscribe()
    }

    /// Returns the volume for an endpoint as a normalized `0.0..=1.0` value.
    pub fn volume(&self, endpoint: AudioEndpoint) -> AudioResult<f32> {
        self.backend.volume(endpoint)
    }

    /// Sets the volume for an endpoint using a normalized `0.0..=1.0` value.
    pub fn set_volume(&self, endpoint: AudioEndpoint, value: f32) -> AudioResult<()> {
        self.backend.set_volume(endpoint, value)
    }

    /// Returns the mute status for an endpoint.
    pub fn mute(&self, endpoint: AudioEndpoint) -> AudioResult<bool> {
        self.backend.mute(endpoint)
    }

    /// Mutes or unmutes an endpoint.
    pub fn set_mute(&self, endpoint: AudioEndpoint, muted: bool) -> AudioResult<()> {
        self.backend.set_mute(endpoint, muted)
    }

    /// Mutes an endpoint.
    pub fn mute_endpoint(&self, endpoint: AudioEndpoint) -> AudioResult<()> {
        self.backend.set_mute(endpoint, true)
    }

    /// Unmutes an endpoint.
    pub fn unmute_endpoint(&self, endpoint: AudioEndpoint) -> AudioResult<()> {
        self.backend.set_mute(endpoint, false)
    }
}
