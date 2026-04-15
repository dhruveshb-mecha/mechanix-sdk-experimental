#[path = "support/audio_helpers.rs"]
mod audio_helpers;

use mechanix_sdk::AudioEndpoint;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let audio = audio_helpers::audio_manager()?;
    let output = audio.mute(AudioEndpoint::Output)?;
    let input = audio.mute(AudioEndpoint::Input)?;

    audio.set_mute(AudioEndpoint::Output, output)?;
    audio.set_mute(AudioEndpoint::Input, input)?;

    println!("AudioManager::set_mute(...): reapplied current output/input mute states");
    Ok(())
}
