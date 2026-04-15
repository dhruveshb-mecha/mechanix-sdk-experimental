#[path = "support/audio_helpers.rs"]
mod audio_helpers;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let audio = audio_helpers::audio_manager()?;

    match audio_helpers::first_device(&audio)? {
        Some(device) => println!(
            "AudioManager::get_device({}): {:?}",
            device.id,
            audio.get_device(&device.id)?
        ),
        None => println!("AudioManager::get_device(...): skipped because no devices were found"),
    }

    Ok(())
}
