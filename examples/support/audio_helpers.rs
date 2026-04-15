#![allow(dead_code)]

use mechanix_sdk::{AudioDevice, AudioManager};

pub fn audio_manager() -> Result<AudioManager, Box<dyn std::error::Error>> {
    Ok(AudioManager::new()?)
}

pub fn first_device(audio: &AudioManager) -> Result<Option<AudioDevice>, Box<dyn std::error::Error>> {
    Ok(audio.list_devices()?.into_iter().next())
}
