#[path = "support/audio_helpers.rs"]
mod audio_helpers;

use mechanix_sdk::AudioEndpoint;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let audio = audio_helpers::audio_manager()?;
    println!(
        "AudioManager::volume(Output): {}",
        audio.volume(AudioEndpoint::Output)?
    );
    println!(
        "AudioManager::volume(Input): {}",
        audio.volume(AudioEndpoint::Input)?
    );
    Ok(())
}
