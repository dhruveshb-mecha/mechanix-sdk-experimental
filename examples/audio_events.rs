use std::time::Duration;

use mechanix_sdk::AudioManager;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let audio = AudioManager::new()?;
    let listener = audio.subscribe()?;

    for _ in 0..2 {
        let event = listener.recv_timeout(Duration::from_secs(2))?;
        println!("event: {:?}", event);
    }

    Ok(())
}
