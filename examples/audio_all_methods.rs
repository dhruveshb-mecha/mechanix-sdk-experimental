use std::time::Duration;

use mechanix_sdk::{AudioEndpoint, AudioEvent, AudioManager};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let audio = AudioManager::new()?;

    println!("new(): ok");
    println!("backend_name(): {}", audio.backend_name());
    println!("health_check(): {:?}", audio.health_check());

    let devices = audio.list_devices()?;
    println!("list_devices(): {:?}", devices);

    if let Some(first_device) = devices.first() {
        println!(
            "get_device({}): {:?}",
            first_device.id,
            audio.get_device(&first_device.id)?
        );
    } else {
        println!("get_device(...): skipped because no devices were found");
    }

    let output_devices = audio.list_output_devices()?;
    let input_devices = audio.list_input_devices()?;
    println!("list_output_devices(): {:?}", output_devices);
    println!("list_input_devices(): {:?}", input_devices);

    let state = audio.state()?;
    println!("state(): {:?}", state);

    let default_output = audio.default_output_device()?;
    let default_input = audio.default_input_device()?;
    println!("default_output_device(): {:?}", default_output);
    println!("default_input_device(): {:?}", default_input);

    if let Some(device) = &default_output {
        audio.set_default_device(&device.id)?;
        println!("set_default_device(output={}): reapplied current default", device.id);
    } else {
        println!("set_default_device(output): skipped because no default output exists");
    }

    if let Some(device) = &default_input {
        audio.set_default_device(&device.id)?;
        println!("set_default_device(input={}): reapplied current default", device.id);
    } else {
        println!("set_default_device(input): skipped because no default input exists");
    }

    let listener = audio.subscribe()?;
    match listener.recv_timeout(Duration::from_secs(2)) {
        Ok(AudioEvent::DevicesChanged(devices)) => {
            println!("subscribe(): first event DevicesChanged({:?})", devices);
        }
        Ok(AudioEvent::StateChanged(state)) => {
            println!("subscribe(): first event StateChanged({:?})", state);
        }
        Err(error) => {
            println!("subscribe(): no event received within timeout: {error}");
        }
    }

    let output_volume = audio.volume(AudioEndpoint::Output)?;
    let input_volume = audio.volume(AudioEndpoint::Input)?;
    println!("volume(Output): {output_volume}");
    println!("volume(Input): {input_volume}");

    audio.set_volume(AudioEndpoint::Output, output_volume)?;
    audio.set_volume(AudioEndpoint::Input, input_volume)?;
    println!("set_volume(...): reapplied current output/input volumes");

    let output_muted = audio.mute(AudioEndpoint::Output)?;
    let input_muted = audio.mute(AudioEndpoint::Input)?;
    println!("mute(Output): {output_muted}");
    println!("mute(Input): {input_muted}");

    audio.set_mute(AudioEndpoint::Output, output_muted)?;
    audio.set_mute(AudioEndpoint::Input, input_muted)?;
    println!("set_mute(...): reapplied current output/input mute states");

    let output_mute_before = audio.mute(AudioEndpoint::Output)?;
    audio.mute_endpoint(AudioEndpoint::Output)?;
    audio.set_mute(AudioEndpoint::Output, output_mute_before)?;
    println!("mute_endpoint(Output): applied and restored");

    let input_mute_before = audio.mute(AudioEndpoint::Input)?;
    audio.mute_endpoint(AudioEndpoint::Input)?;
    audio.set_mute(AudioEndpoint::Input, input_mute_before)?;
    println!("mute_endpoint(Input): applied and restored");

    let output_unmute_before = audio.mute(AudioEndpoint::Output)?;
    audio.unmute_endpoint(AudioEndpoint::Output)?;
    audio.set_mute(AudioEndpoint::Output, output_unmute_before)?;
    println!("unmute_endpoint(Output): applied and restored");

    let input_unmute_before = audio.mute(AudioEndpoint::Input)?;
    audio.unmute_endpoint(AudioEndpoint::Input)?;
    audio.set_mute(AudioEndpoint::Input, input_unmute_before)?;
    println!("unmute_endpoint(Input): applied and restored");

    println!("final state(): {:?}", audio.state()?);

    Ok(())
}
