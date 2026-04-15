#[path = "support/audio_helpers.rs"]
mod audio_helpers;

use mechanix_sdk::AudioEndpoint;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let audio = audio_helpers::audio_manager()?;
    println!(
        "AudioManager::mute(Output): {}",
        audio.mute(AudioEndpoint::Output)?
    );
    println!(
        "AudioManager::mute(Input): {}",
        audio.mute(AudioEndpoint::Input)?
    );
    Ok(())
}
