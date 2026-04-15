# Mechanix SDK Contributor Guide

This document explains the current project structure, how the audio module is
organized, what is available through the public API, and where to add new code
when extending the SDK.

## Project overview

Mechanix SDK is intended to be the shared Rust layer used by in-house
applications. Applications should depend on a stable SDK API instead of
speaking directly to system services or hardware-facing components.

The long-term design is:

- `AudioManager` for audio features
- future `NetworkManager` for network features
- future `BluetoothManager` for bluetooth features
- module-specific error types
- one stable app-facing API per module
- system-specific implementations hidden behind backend traits

## Repository structure

```text
mechanix-sdk/
├── Cargo.toml
├── README.md
├── docs/
│   └── CONTRIBUTING_GUIDE.md
├── examples/
│   ├── audio_all_methods.rs
│   ├── audio_events.rs
│   ├── audio_inspect.rs
│   └── audio_validate_controls.rs
└── src/
    ├── error.rs
    ├── lib.rs
    ├── sdk.rs
    └── modules/
        ├── mod.rs
        ├── audio/
        │   ├── backend.rs
        │   ├── error.rs
        │   ├── events.rs
        │   ├── mod.rs
        │   ├── types.rs
        │   └── pipewire/
        │       ├── controls.rs
        │       ├── discovery.rs
        │       ├── events.rs
        │       ├── mod.rs
        │       └── runtime.rs
        ├── bluetooth/
        │   ├── error.rs
        │   └── mod.rs
        └── network/
            ├── error.rs
            └── mod.rs
```

## Top-level files

### `src/lib.rs`

The crate entrypoint.

Responsibilities:

- exposes the public modules
- re-exports the main public audio types
- keeps app-facing imports simple

### `src/error.rs`

Top-level SDK error type.

Responsibilities:

- wraps module-specific errors
- gives applications a single error surface at the SDK level

### `src/sdk.rs`

High-level SDK wrapper.

Responsibilities:

- exposes `MechanixSdk`
- owns module facades such as `audio`

## Module layout

### `src/modules/audio/mod.rs`

Main app-facing audio facade.

Responsibilities:

- defines `AudioManager`
- forwards app calls to the selected backend
- keeps the application API stable even if the backend changes

### `src/modules/audio/backend.rs`

Audio backend contract.

Responsibilities:

- defines the methods every audio backend must implement
- keeps `AudioManager` backend-agnostic

### `src/modules/audio/types.rs`

Shared audio data types.

Responsibilities:

- `AudioDevice`
- `AudioDeviceId`
- `AudioDeviceKind`
- `AudioEndpoint`
- `AudioState`

### `src/modules/audio/error.rs`

Audio-specific error types.

Responsibilities:

- connection failures
- parse failures
- unsupported operations
- device lookup failures

### `src/modules/audio/events.rs`

Public listener/event types.

Responsibilities:

- `AudioEvent`
- `AudioEventListener`

## PipeWire backend layout

### `src/modules/audio/pipewire/mod.rs`

Backend entrypoint.

Responsibilities:

- defines `PipeWireAudioBackend`
- implements the `AudioBackend` trait
- routes work into discovery, control, or event helpers

### `src/modules/audio/pipewire/runtime.rs`

PipeWire runtime creation.

Responsibilities:

- creates `MainLoopRc`
- creates `ContextRc`
- connects `CoreRc`
- fetches `RegistryRc`

### `src/modules/audio/pipewire/discovery.rs`

Native PipeWire discovery path.

Responsibilities:

- registry round-trips
- metadata tracking for default sink/source
- node binding
- node `Props` subscription and parsing
- building `DiscoveredAudioState`

### `src/modules/audio/pipewire/controls.rs`

Native PipeWire control path.

Responsibilities:

- default-device switching through PipeWire metadata
- mute/unmute through native node `Props`
- volume reads and writes through native node `Props`

### `src/modules/audio/pipewire/events.rs`

Audio event production path.

Responsibilities:

- creates the listener worker
- emits `DevicesChanged`
- emits `StateChanged`

Note:

The current event implementation is good enough for internal use and examples,
but it is still transitional. It refreshes native snapshots on a timer instead
of holding one long-lived PipeWire listener graph for the full subscription
lifetime.

## Public audio API

Applications should go through `AudioManager`.

### Construction

- `AudioManager::new() -> AudioResult<AudioManager>`
- `AudioManager::with_backend(backend) -> AudioManager`

### General

- `backend_name() -> &'static str`
- `health_check() -> AudioResult<()>`
- `subscribe() -> AudioResult<AudioEventListener>`

### Device discovery

- `list_devices() -> AudioResult<Vec<AudioDevice>>`
- `get_device(device_id: &str) -> AudioResult<AudioDevice>`
- `list_output_devices() -> AudioResult<Vec<AudioDevice>>`
- `list_input_devices() -> AudioResult<Vec<AudioDevice>>`
- `default_output_device() -> AudioResult<Option<AudioDevice>>`
- `default_input_device() -> AudioResult<Option<AudioDevice>>`
- `set_default_device(device_id: &AudioDeviceId) -> AudioResult<()>`

### Endpoint state and control

- `state() -> AudioResult<AudioState>`
- `volume(endpoint: AudioEndpoint) -> AudioResult<f32>`
- `set_volume(endpoint: AudioEndpoint, value: f32) -> AudioResult<()>`
- `mute(endpoint: AudioEndpoint) -> AudioResult<bool>`
- `set_mute(endpoint: AudioEndpoint, muted: bool) -> AudioResult<()>`
- `mute_endpoint(endpoint: AudioEndpoint) -> AudioResult<()>`
- `unmute_endpoint(endpoint: AudioEndpoint) -> AudioResult<()>`

## What the examples validate

### `examples/audio_all_methods.rs`

Validates:

- `new`
- `backend_name`
- `health_check`
- `list_devices`
- `get_device`
- `list_output_devices`
- `list_input_devices`
- `state`
- `default_output_device`
- `default_input_device`
- `set_default_device`
- `subscribe`
- `volume`
- `set_volume`
- `mute`
- `set_mute`
- `mute_endpoint`
- `unmute_endpoint`

This is the most complete API walkthrough example. It is written to be safe on a
developer machine by reapplying current defaults, volume values, and mute state.

### `examples/audio_inspect.rs`

Validates:

- backend construction
- health check
- device discovery
- default device detection
- volume and mute reads
- state snapshot generation

### `examples/audio_validate_controls.rs`

Validates:

- `get_device`
- `set_default_device`
- `set_mute`
- `set_volume`

This example is intentionally safe: it reapplies the current state rather than
forcing a visible change.

### `examples/audio_events.rs`

Validates:

- event subscription
- device-change event emission
- state-change event emission

## How to add a new audio feature

When adding new audio functionality, use this rule of thumb:

1. Add or update shared public types in `types.rs` if the app-facing model changes.
2. Add the public method in `audio/mod.rs`.
3. Add the backend contract in `audio/backend.rs`.
4. Implement it in `pipewire/mod.rs` and push the low-level logic into the
   correct helper file.
5. If the change needs new parsing or PipeWire object tracking, prefer
   `pipewire/discovery.rs`.
6. If the change performs writes or direct system control, prefer
   `pipewire/controls.rs`.
7. If the change emits notifications, prefer `pipewire/events.rs`.
8. Add or update an example to validate the behavior.

## How to add a new module

When adding `network` or `bluetooth`, follow the same pattern:

1. Create `src/modules/<module>/mod.rs`
2. Create `src/modules/<module>/error.rs`
3. Create module types if needed
4. Add the module to `src/modules/mod.rs`
5. Re-export app-facing types from `src/lib.rs` if they should be public
6. Keep backend-specific code isolated under the module

## Current limitations

The current code is in a strong internal-SDK state, but not final production
shape yet.

Known limitations:

- event subscriptions are still snapshot-polling based
- there are no dedicated integration tests for live device changes
- volume mapping currently assumes the common PipeWire cubic scale
- network and bluetooth modules are still placeholders

## Validation commands

Use these from the project root:

```bash
cargo check
cargo test
cargo run --example audio_all_methods
cargo run --example audio_inspect
cargo run --example audio_validate_controls
cargo run --example audio_events
```
