use mechanix_sdk::AudioManager;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let audio = AudioManager::new()?;

    println!("backend: {}", audio.backend_name());
    println!("health_check: {:?}", audio.health_check());
    println!("output_volume: {:?}", audio.volume(mechanix_sdk::AudioEndpoint::Output)?);
    println!("input_volume: {:?}", audio.volume(mechanix_sdk::AudioEndpoint::Input)?);
    println!("output_muted: {:?}", audio.mute(mechanix_sdk::AudioEndpoint::Output)?);
    println!("input_muted: {:?}", audio.mute(mechanix_sdk::AudioEndpoint::Input)?);
    println!("default_output: {:?}", audio.default_output_device()?);
    println!("default_input: {:?}", audio.default_input_device()?);
    println!("state: {:?}", audio.state()?);
    println!("outputs: {:?}", audio.list_output_devices()?);
    println!("inputs: {:?}", audio.list_input_devices()?);

    Ok(())
}
