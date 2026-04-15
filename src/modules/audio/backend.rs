use crate::modules::audio::{
    error::AudioResult, AudioDevice, AudioDeviceId, AudioEndpoint, AudioEventListener,
    AudioState,
};

/// Shared contract for audio backends.
pub trait AudioBackend: std::fmt::Debug {
    fn backend_name(&self) -> &'static str;
    fn health_check(&self) -> AudioResult<()>;
    fn get_device(&self, device_id: &str) -> AudioResult<AudioDevice>;
    fn list_devices(&self) -> AudioResult<Vec<AudioDevice>>;
    fn list_output_devices(&self) -> AudioResult<Vec<AudioDevice>>;
    fn list_input_devices(&self) -> AudioResult<Vec<AudioDevice>>;
    fn state(&self) -> AudioResult<AudioState>;
    fn default_output_device(&self) -> AudioResult<Option<AudioDevice>>;
    fn default_input_device(&self) -> AudioResult<Option<AudioDevice>>;
    fn set_default_device(&self, device_id: &AudioDeviceId) -> AudioResult<()>;
    fn subscribe(&self) -> AudioResult<AudioEventListener>;
    fn volume(&self, endpoint: AudioEndpoint) -> AudioResult<f32>;
    fn set_volume(&self, endpoint: AudioEndpoint, value: f32) -> AudioResult<()>;
    fn mute(&self, endpoint: AudioEndpoint) -> AudioResult<bool>;
    fn set_mute(&self, endpoint: AudioEndpoint, muted: bool) -> AudioResult<()>;
}
