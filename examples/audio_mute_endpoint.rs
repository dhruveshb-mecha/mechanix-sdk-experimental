#[path = "support/audio_helpers.rs"]
mod audio_helpers;

use mechanix_sdk::AudioEndpoint;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let audio = audio_helpers::audio_manager()?;

    let output_before = audio.mute(AudioEndpoint::Output)?;
    audio.mute_endpoint(AudioEndpoint::Output)?;
    audio.set_mute(AudioEndpoint::Output, output_before)?;
    println!("AudioManager::mute_endpoint(Output): applied and restored");

    let input_before = audio.mute(AudioEndpoint::Input)?;
    audio.mute_endpoint(AudioEndpoint::Input)?;
    audio.set_mute(AudioEndpoint::Input, input_before)?;
    println!("AudioManager::mute_endpoint(Input): applied and restored");

    Ok(())
}
