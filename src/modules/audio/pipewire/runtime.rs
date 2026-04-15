use pipewire as pw;

use crate::modules::audio::{AudioError, AudioResult};

#[derive(Debug)]
pub(crate) struct PipeWireRuntime {
    pub(crate) mainloop: pw::main_loop::MainLoopRc,
    pub(crate) context: pw::context::ContextRc,
    pub(crate) core: pw::core::CoreRc,
    pub(crate) registry: pw::registry::RegistryRc,
}

impl PipeWireRuntime {
    pub(crate) fn connect() -> AudioResult<Self> {
        let mainloop = pw::main_loop::MainLoopRc::new(None).map_err(|error| {
            AudioError::ConnectionFailed {
                message: error.to_string(),
            }
        })?;
        let context = pw::context::ContextRc::new(&mainloop, None).map_err(|error| {
            AudioError::ConnectionFailed {
                message: error.to_string(),
            }
        })?;
        let core = context
            .connect_rc(None)
            .map_err(|error| AudioError::ConnectionFailed {
                message: error.to_string(),
            })?;
        let registry = core.get_registry_rc().map_err(|error| AudioError::ConnectionFailed {
            message: error.to_string(),
        })?;

        Ok(Self {
            mainloop,
            context,
            core,
            registry,
        })
    }
}
