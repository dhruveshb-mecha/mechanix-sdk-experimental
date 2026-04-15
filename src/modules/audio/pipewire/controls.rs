use std::{cell::Cell, io::Cursor, rc::Rc};

use pipewire as pw;
use pw::{
    metadata::Metadata,
    permissions::PermissionFlags,
    registry::GlobalObject,
    spa::{
        pod::{Pod, Property, PropertyFlags, Value, ValueArray},
        pod::serialize::PodSerializer,
        param::ParamType,
    },
    types::ObjectType,
};

use crate::modules::audio::{
    AudioDevice, AudioEndpoint, AudioError, AudioResult,
};

use super::{discovery::inspect_registry, runtime::PipeWireRuntime};

pub(crate) fn get_volume(endpoint: AudioEndpoint) -> AudioResult<f32> {
    Ok(inspect_registry()?.state().volume_for(endpoint))
}

pub(crate) fn get_mute(endpoint: AudioEndpoint) -> AudioResult<bool> {
    Ok(inspect_registry()?.state().mute_for(endpoint))
}

pub(crate) fn set_volume(endpoint: AudioEndpoint, value: f32) -> AudioResult<()> {
    let snapshot = inspect_registry()?;
    let node = snapshot.default_node(endpoint).ok_or(AudioError::BackendUnavailable)?;
    let channel_count = node.channel_volumes.len().max(1);
    let linear = value.powi(3);
    let param = props_param(None, Some(vec![linear; channel_count]))?;

    with_bound_node(node.object_id, move |runtime, node| {
        node.set_param(ParamType::Props, 0, &param);
        roundtrip(runtime)
    })
}

pub(crate) fn set_mute(endpoint: AudioEndpoint, muted: bool) -> AudioResult<()> {
    let snapshot = inspect_registry()?;
    let node = snapshot.default_node(endpoint).ok_or(AudioError::BackendUnavailable)?;
    let param = props_param(Some(muted), None)?;

    with_bound_node(node.object_id, move |runtime, node| {
        node.set_param(ParamType::Props, 0, &param);
        roundtrip(runtime)
    })
}

pub(crate) fn set_default_device(device: &AudioDevice) -> AudioResult<()> {
    let snapshot = inspect_registry()?;
    let target = snapshot
        .devices()
        .into_iter()
        .find(|candidate| candidate.id == device.id)
        .ok_or_else(|| AudioError::DeviceNotFound {
            device_id: device.id.clone(),
        })?;
    let key = match target.kind {
        crate::modules::audio::AudioDeviceKind::Input => "default.audio.source",
        crate::modules::audio::AudioDeviceKind::Output => "default.audio.sink",
    };
    let configured_key = match target.kind {
        crate::modules::audio::AudioDeviceKind::Input => "default.configured.audio.source",
        crate::modules::audio::AudioDeviceKind::Output => "default.configured.audio.sink",
    };
    let node_name = snapshot
        .node_name_for_device_id(&target.id)
        .ok_or_else(|| AudioError::DeviceNotFound {
            device_id: target.id.clone(),
        })?;

    with_default_metadata(|runtime, metadata| {
        let value = format!(r#"{{"name":"{node_name}"}}"#);
        metadata.set_property(0, key, Some("Spa:String:JSON"), Some(&value));
        metadata.set_property(0, configured_key, Some("Spa:String:JSON"), Some(&value));
        roundtrip(runtime)
    })
}

fn props_param(mute: Option<bool>, channel_volumes: Option<Vec<f32>>) -> AudioResult<&'static Pod> {
    let mut properties = Vec::new();

    if let Some(muted) = mute {
        properties.push(Property {
            key: pw::spa::sys::SPA_PROP_mute,
            flags: PropertyFlags::empty(),
            value: Value::Bool(muted),
        });
    }

    if let Some(channel_volumes) = channel_volumes {
        properties.push(Property {
            key: pw::spa::sys::SPA_PROP_channelVolumes,
            flags: PropertyFlags::empty(),
            value: Value::ValueArray(ValueArray::Float(channel_volumes)),
        });
    }

    let bytes = PodSerializer::serialize(
        Cursor::new(Vec::new()),
        &Value::Object(pw::spa::pod::Object {
            type_: pw::spa::sys::SPA_TYPE_OBJECT_Props,
            id: pw::spa::sys::SPA_PARAM_Props,
            properties,
        }),
    )
    .map_err(|error| AudioError::PipeWire {
        message: error.to_string(),
    })?
    .0
    .into_inner();

    let leaked = Box::leak(bytes.into_boxed_slice());
    Pod::from_bytes(leaked).ok_or_else(|| AudioError::ParseFailed {
        message: "failed to convert serialized props into a pod".to_string(),
    })
}

fn with_bound_node<T, F>(object_id: u32, action: F) -> AudioResult<T>
where
    F: FnOnce(&PipeWireRuntime, &pw::node::Node) -> AudioResult<T>,
{
    let runtime = PipeWireRuntime::connect()?;
    let global = GlobalObject {
        id: object_id,
        permissions: PermissionFlags::R | PermissionFlags::W,
        type_: ObjectType::Node,
        version: 3,
        props: None::<pw::properties::PropertiesBox>,
    };
    let node = runtime.registry.bind::<pw::node::Node, _>(&global)?;

    action(&runtime, &node)
}

fn with_default_metadata<T, F>(action: F) -> AudioResult<T>
where
    F: FnOnce(&PipeWireRuntime, &Metadata) -> AudioResult<T>,
{
    let runtime = PipeWireRuntime::connect()?;
    let metadata_id = find_default_metadata_id(&runtime)?;
    let global = GlobalObject {
        id: metadata_id,
        permissions: PermissionFlags::R | PermissionFlags::W | PermissionFlags::M,
        type_: ObjectType::Metadata,
        version: 3,
        props: None::<pw::properties::PropertiesBox>,
    };
    let metadata = runtime.registry.bind::<Metadata, _>(&global)?;

    action(&runtime, &metadata)
}

fn find_default_metadata_id(runtime: &PipeWireRuntime) -> AudioResult<u32> {
    let found = Rc::new(Cell::new(None::<u32>));
    let done = Rc::new(Cell::new(false));

    let found_clone = found.clone();
    let loop_clone = runtime.mainloop.clone();
    let done_clone = done.clone();
    let pending = runtime.core.sync(0).map_err(AudioError::from)?;
    let core_listener = runtime
        .core
        .add_listener_local()
        .done(move |id, seq| {
            if id == pw::core::PW_ID_CORE && seq == pending {
                done_clone.set(true);
                loop_clone.quit();
            }
        })
        .register();
    let registry_listener = runtime
        .registry
        .add_listener_local()
        .global(move |global| {
            if global.type_ == ObjectType::Metadata
                && global.props.and_then(|props| props.get("metadata.name")) == Some("default")
            {
                found_clone.set(Some(global.id));
            }
        })
        .register();

    while !done.get() {
        runtime.mainloop.run();
    }

    drop(registry_listener);
    drop(core_listener);

    found.get().ok_or(AudioError::BackendUnavailable)
}

fn roundtrip(runtime: &PipeWireRuntime) -> AudioResult<()> {
    let done = Rc::new(Cell::new(false));
    let loop_clone = runtime.mainloop.clone();
    let done_clone = done.clone();
    let pending = runtime.core.sync(0).map_err(AudioError::from)?;
    let listener = runtime
        .core
        .add_listener_local()
        .done(move |id, seq| {
            if id == pw::core::PW_ID_CORE && seq == pending {
                done_clone.set(true);
                loop_clone.quit();
            }
        })
        .register();

    while !done.get() {
        runtime.mainloop.run();
    }

    drop(listener);
    Ok(())
}

trait StateAccess {
    fn volume_for(&self, endpoint: AudioEndpoint) -> f32;
    fn mute_for(&self, endpoint: AudioEndpoint) -> bool;
}

impl StateAccess for crate::modules::audio::AudioState {
    fn volume_for(&self, endpoint: AudioEndpoint) -> f32 {
        match endpoint {
            AudioEndpoint::Input => self.input_volume,
            AudioEndpoint::Output => self.output_volume,
        }
    }

    fn mute_for(&self, endpoint: AudioEndpoint) -> bool {
        match endpoint {
            AudioEndpoint::Input => self.input_muted,
            AudioEndpoint::Output => self.output_muted,
        }
    }
}
