#[path = "support/audio_helpers.rs"]
mod audio_helpers;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _audio = audio_helpers::audio_manager()?;
    println!("AudioManager::new(): ok");
    Ok(())
}
