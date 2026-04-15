use crate::modules::audio::{AudioManager, PipeWireAudioBackend};

/// Main SDK entrypoint for in-house Mechanix applications.
#[derive(Debug)]
pub struct MechanixSdk {
    audio: AudioManager<PipeWireAudioBackend>,
}

impl MechanixSdk {
    /// Creates a new SDK instance with the default system backends.
    pub fn new() -> Result<Self, crate::error::SdkError> {
        Ok(Self {
            audio: AudioManager::new()?,
        })
    }

    /// Returns the audio module facade.
    pub fn audio(&self) -> &AudioManager<PipeWireAudioBackend> {
        &self.audio
    }
}
