#[path = "support/audio_helpers.rs"]
mod audio_helpers;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let audio = audio_helpers::audio_manager()?;

    if let Some(device) = audio.default_output_device()? {
        audio.set_default_device(&device.id)?;
        println!(
            "AudioManager::set_default_device({}): reapplied current output default",
            device.id
        );
    }

    if let Some(device) = audio.default_input_device()? {
        audio.set_default_device(&device.id)?;
        println!(
            "AudioManager::set_default_device({}): reapplied current input default",
            device.id
        );
    }

    Ok(())
}
