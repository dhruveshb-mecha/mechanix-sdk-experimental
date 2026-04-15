#[path = "support/audio_helpers.rs"]
mod audio_helpers;

use std::time::Duration;

use mechanix_sdk::AudioEvent;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let audio = audio_helpers::audio_manager()?;
    let listener = audio.subscribe()?;

    match listener.recv_timeout(Duration::from_secs(2))? {
        AudioEvent::DevicesChanged(devices) => {
            println!("AudioManager::subscribe(): DevicesChanged({devices:?})");
        }
        AudioEvent::StateChanged(state) => {
            println!("AudioManager::subscribe(): StateChanged({state:?})");
        }
    }

    Ok(())
}
