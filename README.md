# mechanix-sdk

Mechanix SDK is a Rust library that provides a stable, application-facing API
for platform capabilities while keeping lower-level system integration inside
the SDK.

## Current scope

- `audio`: PipeWire-backed audio module with discovery, default-device switching,
  mute/unmute, volume control, and event subscription
- `network`: placeholder module boundary for future work
- `bluetooth`: placeholder module boundary for future work

## Design goals

- Keep the public SDK ergonomic for in-house applications
- Hide system-specific details behind backend implementations
- Separate each module into its own files and custom error types
- Make future expansion straightforward without restructuring the crate

## Quick start

```bash
cargo check
cargo test
cargo run --example audio_inspect
```

Useful examples:

- `cargo run --example audio_all_methods`
  Walks through every current `AudioManager` method in one place.
- `cargo run --example audio_manager_new`
- `cargo run --example audio_backend_name`
- `cargo run --example audio_health_check`
- `cargo run --example audio_list_devices`
- `cargo run --example audio_get_device`
- `cargo run --example audio_list_output_devices`
- `cargo run --example audio_list_input_devices`
- `cargo run --example audio_state`
- `cargo run --example audio_default_output_device`
- `cargo run --example audio_default_input_device`
- `cargo run --example audio_set_default_device`
- `cargo run --example audio_subscribe`
- `cargo run --example audio_volume`
- `cargo run --example audio_set_volume`
- `cargo run --example audio_mute`
- `cargo run --example audio_set_mute`
- `cargo run --example audio_mute_endpoint`
- `cargo run --example audio_unmute_endpoint`
- `cargo run --example audio_inspect`
  Prints discovered devices, defaults, volume, mute, and state.
- `cargo run --example audio_validate_controls`
  Safely reapplies the current defaults, mute state, and volume state.
- `cargo run --example audio_events`
  Prints the first two audio events emitted by the listener API.

## Public audio API

The main app-facing entrypoint is `mechanix_sdk::AudioManager`.

Available methods today:

- `AudioManager::new()`
- `AudioManager::backend_name()`
- `AudioManager::health_check()`
- `AudioManager::list_devices()`
- `AudioManager::get_device(device_id)`
- `AudioManager::list_output_devices()`
- `AudioManager::list_input_devices()`
- `AudioManager::state()`
- `AudioManager::default_output_device()`
- `AudioManager::default_input_device()`
- `AudioManager::set_default_device(device_id)`
- `AudioManager::subscribe()`
- `AudioManager::volume(endpoint)`
- `AudioManager::set_volume(endpoint, value)`
- `AudioManager::mute(endpoint)`
- `AudioManager::set_mute(endpoint, muted)`
- `AudioManager::mute_endpoint(endpoint)`
- `AudioManager::unmute_endpoint(endpoint)`

See a single end-to-end usage example here:

- [`examples/audio_all_methods.rs`](examples/audio_all_methods.rs)

See the contributor guide for project structure and extension notes:

- [`docs/CONTRIBUTING_GUIDE.md`](docs/CONTRIBUTING_GUIDE.md)
