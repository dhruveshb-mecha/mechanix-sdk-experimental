/// Stable identifier used for audio devices inside the SDK.
pub type AudioDeviceId = String;

/// Audio device direction/category.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioDeviceKind {
    Input,
    Output,
}

/// High-level endpoint used by applications.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioEndpoint {
    Input,
    Output,
}

/// App-facing audio device description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioDevice {
    pub id: AudioDeviceId,
    pub name: String,
    pub kind: AudioDeviceKind,
    pub is_default: bool,
    pub is_available: bool,
}

/// Snapshot of key audio state that apps commonly need.
#[derive(Debug, Clone, PartialEq)]
pub struct AudioState {
    pub output_volume: f32,
    pub input_volume: f32,
    pub output_muted: bool,
    pub input_muted: bool,
    pub default_output: Option<AudioDevice>,
    pub default_input: Option<AudioDevice>,
}
