#[path = "support/audio_helpers.rs"]
mod audio_helpers;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let audio = audio_helpers::audio_manager()?;
    println!("AudioManager::state(): {:?}", audio.state()?);
    Ok(())
}
