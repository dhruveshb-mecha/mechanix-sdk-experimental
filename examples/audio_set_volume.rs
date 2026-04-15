#[path = "support/audio_helpers.rs"]
mod audio_helpers;

use mechanix_sdk::AudioEndpoint;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let audio = audio_helpers::audio_manager()?;
    let output = audio.volume(AudioEndpoint::Output)?;
    let input = audio.volume(AudioEndpoint::Input)?;

    audio.set_volume(AudioEndpoint::Output, output)?;
    audio.set_volume(AudioEndpoint::Input, input)?;

    println!("AudioManager::set_volume(...): reapplied current output/input volumes");
    Ok(())
}
