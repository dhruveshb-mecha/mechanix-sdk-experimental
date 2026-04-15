mod controls;
mod discovery;
mod events;
mod runtime;

use pipewire as pw;

use crate::modules::audio::{
    AudioBackend, AudioDevice, AudioDeviceId, AudioEndpoint, AudioError, AudioEventListener,
    AudioResult, AudioState,
};

pub(crate) use discovery::DiscoveredAudioState;
pub(crate) use runtime::PipeWireRuntime;

/// PipeWire-backed audio implementation.
///
/// Discovery uses `pipewire-rs` directly. Control operations currently use
/// `wpctl`, which is WirePlumber's stable CLI over the active PipeWire session.
#[derive(Debug)]
pub struct PipeWireAudioBackend {
    _mainloop: pw::main_loop::MainLoopRc,
    _context: pw::context::ContextRc,
    _core: pw::core::CoreRc,
    _registry: pw::registry::RegistryRc,
}

impl PipeWireAudioBackend {
    pub fn connect() -> AudioResult<Self> {
        let runtime = PipeWireRuntime::connect()?;

        Ok(Self {
            _mainloop: runtime.mainloop,
            _context: runtime.context,
            _core: runtime.core,
            _registry: runtime.registry,
        })
    }

    fn inspect_registry(&self) -> AudioResult<DiscoveredAudioState> {
        discovery::inspect_registry()
    }

    fn validate_volume(value: f32) -> AudioResult<()> {
        if (0.0..=1.0).contains(&value) {
            Ok(())
        } else {
            Err(AudioError::InvalidVolume { value })
        }
    }
}

impl AudioBackend for PipeWireAudioBackend {
    fn backend_name(&self) -> &'static str {
        "pipewire"
    }

    fn health_check(&self) -> AudioResult<()> {
        let _ = self.inspect_registry()?;
        Ok(())
    }

    fn get_device(&self, device_id: &str) -> AudioResult<AudioDevice> {
        self.inspect_registry()?
            .devices()
            .into_iter()
            .find(|device| device.id == device_id)
            .ok_or_else(|| AudioError::DeviceNotFound {
                device_id: device_id.to_string(),
            })
    }

    fn list_devices(&self) -> AudioResult<Vec<AudioDevice>> {
        Ok(self.inspect_registry()?.devices())
    }

    fn list_output_devices(&self) -> AudioResult<Vec<AudioDevice>> {
        Ok(self.inspect_registry()?.output_devices())
    }

    fn list_input_devices(&self) -> AudioResult<Vec<AudioDevice>> {
        Ok(self.inspect_registry()?.input_devices())
    }

    fn state(&self) -> AudioResult<AudioState> {
        Ok(self.inspect_registry()?.state())
    }

    fn default_output_device(&self) -> AudioResult<Option<AudioDevice>> {
        Ok(self.inspect_registry()?.default_output_device())
    }

    fn default_input_device(&self) -> AudioResult<Option<AudioDevice>> {
        Ok(self.inspect_registry()?.default_input_device())
    }

    fn set_default_device(&self, device_id: &AudioDeviceId) -> AudioResult<()> {
        let device = self.get_device(device_id)?;
        controls::set_default_device(&device)
    }

    fn subscribe(&self) -> AudioResult<AudioEventListener> {
        events::subscribe()
    }

    fn volume(&self, endpoint: AudioEndpoint) -> AudioResult<f32> {
        controls::get_volume(endpoint)
    }

    fn set_volume(&self, endpoint: AudioEndpoint, value: f32) -> AudioResult<()> {
        Self::validate_volume(value)?;
        controls::set_volume(endpoint, value)
    }

    fn mute(&self, endpoint: AudioEndpoint) -> AudioResult<bool> {
        controls::get_mute(endpoint)
    }

    fn set_mute(&self, endpoint: AudioEndpoint, muted: bool) -> AudioResult<()> {
        controls::set_mute(endpoint, muted)
    }
}
