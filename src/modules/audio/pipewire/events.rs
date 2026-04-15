use std::{
    sync::mpsc,
    thread,
};

use crate::modules::audio::{
    AudioEvent, AudioEventListener, AudioResult,
};

use super::discovery::inspect_registry;

pub(crate) fn subscribe() -> AudioResult<AudioEventListener> {
    let (event_tx, event_rx) = mpsc::channel();
    let (stop_tx, stop_rx) = mpsc::channel();

    let worker = thread::spawn(move || {
        let mut last_devices = None;
        let mut last_state = None;

        loop {
            if stop_rx.try_recv().is_ok() {
                break;
            }

            if let Ok(snapshot) = inspect_registry() {
                let devices = snapshot.devices();
                let state = snapshot.state();

                if last_devices.as_ref() != Some(&devices) {
                    let _ = event_tx.send(AudioEvent::DevicesChanged(devices.clone()));
                    last_devices = Some(devices);
                }

                if last_state.as_ref() != Some(&state) {
                    let _ = event_tx.send(AudioEvent::StateChanged(state.clone()));
                    last_state = Some(state);
                }
            }

            thread::sleep(std::time::Duration::from_millis(500));
        }
    });

    Ok(AudioEventListener::new(event_rx, stop_tx, worker))
}
