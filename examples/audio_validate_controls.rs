use mechanix_sdk::{AudioEndpoint, AudioManager};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let audio = AudioManager::new()?;
    let state = audio.state()?;

    println!("starting_state: {:?}", state);

    if let Some(device) = state.default_output.clone() {
        let resolved = audio.get_device(&device.id)?;
        println!("resolved_default_output: {:?}", resolved);
        audio.set_default_device(&device.id)?;
        println!("reapplied_default_output: {}", device.id);
    }

    if let Some(device) = state.default_input.clone() {
        let resolved = audio.get_device(&device.id)?;
        println!("resolved_default_input: {:?}", resolved);
        audio.set_default_device(&device.id)?;
        println!("reapplied_default_input: {}", device.id);
    }

    let output_muted = audio.mute(AudioEndpoint::Output)?;
    let input_muted = audio.mute(AudioEndpoint::Input)?;
    audio.set_mute(AudioEndpoint::Output, output_muted)?;
    audio.set_mute(AudioEndpoint::Input, input_muted)?;
    println!("reapplied_mute_state: output={output_muted} input={input_muted}");

    let output_volume = audio.volume(AudioEndpoint::Output)?;
    let input_volume = audio.volume(AudioEndpoint::Input)?;
    audio.set_volume(AudioEndpoint::Output, output_volume)?;
    audio.set_volume(AudioEndpoint::Input, input_volume)?;
    println!("reapplied_volume_state: output={output_volume} input={input_volume}");

    println!("final_state: {:?}", audio.state()?);

    Ok(())
}
