use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

use pipewire as pw;
use pw::{
    metadata::Metadata,
    node::Node,
    registry::GlobalObject,
    spa::{
        pod::{deserialize::PodDeserializer, Pod, Value, ValueArray},
        param::ParamType,
    },
    spa::utils::dict::DictRef,
    types::ObjectType,
};
use serde_json::Value as JsonValue;

use crate::modules::audio::{
    AudioDevice, AudioDeviceKind, AudioEndpoint, AudioError, AudioResult, AudioState,
};

use super::runtime::PipeWireRuntime;

pub(crate) fn inspect_registry() -> AudioResult<DiscoveredAudioState> {
    let runtime = PipeWireRuntime::connect()?;
    let state = Rc::new(RefCell::new(DiscoveredAudioState::default()));
    let done = Rc::new(Cell::new(false));
    let pending = Rc::new(Cell::new(0));
    let pending_armed = Rc::new(Cell::new(false));
    let sync_round = Rc::new(Cell::new(0));
    let metadata_proxies = Rc::new(RefCell::new(Vec::<Metadata>::new()));
    let metadata_listeners = Rc::new(RefCell::new(Vec::<pw::metadata::MetadataListener>::new()));
    let node_proxies = Rc::new(RefCell::new(Vec::<Node>::new()));
    let node_listeners = Rc::new(RefCell::new(Vec::<pw::node::NodeListener>::new()));

    let done_clone = done.clone();
    let loop_clone = runtime.mainloop.clone();
    let core_clone = runtime.core.clone();
    let pending_clone = pending.clone();
    let pending_armed_clone = pending_armed.clone();
    let sync_round_clone = sync_round.clone();
    let core_listener = runtime
        .core
        .add_listener_local()
        .done(move |id, seq| {
            if id == pw::core::PW_ID_CORE
                && pending_armed_clone.get()
                && seq.raw() == pending_clone.get()
            {
                if sync_round_clone.get() == 0 {
                    match core_clone.sync(0) {
                        Ok(next_sync) => {
                            pending_clone.set(next_sync.raw());
                            sync_round_clone.set(1);
                        }
                        Err(_) => {
                            done_clone.set(true);
                            loop_clone.quit();
                        }
                    }
                } else {
                    done_clone.set(true);
                    loop_clone.quit();
                }
            }
        })
        .register();

    let registry_clone = runtime.registry.clone();
    let state_clone = state.clone();
    let metadata_proxies_clone = metadata_proxies.clone();
    let metadata_listeners_clone = metadata_listeners.clone();
    let node_proxies_clone = node_proxies.clone();
    let node_listeners_clone = node_listeners.clone();
    let registry_listener = runtime
        .registry
        .add_listener_local()
        .global(move |global| {
            handle_global(
                &registry_clone,
                &state_clone,
                &metadata_proxies_clone,
                &metadata_listeners_clone,
                &node_proxies_clone,
                &node_listeners_clone,
                global,
            );
        })
        .global_remove({
            let state = state.clone();
            move |id| {
                state.borrow_mut().remove_node(id);
            }
        })
        .register();

    let sync_seq = runtime.core.sync(0).map_err(AudioError::from)?;
    pending.set(sync_seq.raw());
    pending_armed.set(true);

    while !done.get() {
        runtime.mainloop.run();
    }

    drop(registry_listener);
    drop(core_listener);

    Ok(state.borrow().clone())
}

fn handle_global(
    registry: &pw::registry::RegistryRc,
    state: &Rc<RefCell<DiscoveredAudioState>>,
    metadata_proxies: &Rc<RefCell<Vec<Metadata>>>,
    metadata_listeners: &Rc<RefCell<Vec<pw::metadata::MetadataListener>>>,
    node_proxies: &Rc<RefCell<Vec<Node>>>,
    node_listeners: &Rc<RefCell<Vec<pw::node::NodeListener>>>,
    global: &GlobalObject<&DictRef>,
) {
    match global.type_ {
        ObjectType::Node => {
            if let Some(node) = RegistryAudioNode::from_global(global) {
                let node_id = node.object_id;
                state.borrow_mut().upsert_node(node);

                if let Ok(proxy) = registry.bind::<Node, _>(global) {
                    let state_clone = state.clone();
                    let listener = proxy
                        .add_listener_local()
                        .param(move |_seq, id, _index, _next, param| {
                            if id == ParamType::Props {
                                if let Some(param) = param {
                                    if let Ok(props) = parse_node_props(param) {
                                        state_clone.borrow_mut().update_node_props(node_id, props);
                                    }
                                }
                            }
                        })
                        .register();

                    proxy.subscribe_params(&[ParamType::Props]);
                    proxy.enum_params(0, Some(ParamType::Props), 0, u32::MAX);

                    node_proxies.borrow_mut().push(proxy);
                    node_listeners.borrow_mut().push(listener);
                }
            }
        }
        ObjectType::Metadata => {
            if global.props.and_then(|props| props.get("metadata.name")) != Some("default") {
                return;
            }

            if let Ok(metadata) = registry.bind::<Metadata, _>(global) {
                let state_clone = state.clone();
                let listener = metadata
                    .add_listener_local()
                    .property(move |_subject, key, _type_, value| {
                        if let (Some(key), Some(value)) = (key, value) {
                            state_clone.borrow_mut().apply_metadata(key, value);
                        }
                        0
                    })
                    .register();

                metadata_proxies.borrow_mut().push(metadata);
                metadata_listeners.borrow_mut().push(listener);
            }
        }
        _ => {}
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) struct DiscoveredAudioState {
    pub(crate) nodes: HashMap<String, RegistryAudioNode>,
    default_output_name: Option<String>,
    default_input_name: Option<String>,
}

impl DiscoveredAudioState {
    fn upsert_node(&mut self, node: RegistryAudioNode) {
        self.nodes.insert(node.lookup_name().to_string(), node);
    }

    fn apply_metadata(&mut self, key: &str, value: &str) {
        let parsed_name = parse_metadata_name(value);

        match key {
            "default.audio.sink" | "default.configured.audio.sink" => {
                self.default_output_name = parsed_name;
            }
            "default.audio.source" | "default.configured.audio.source" => {
                self.default_input_name = parsed_name;
            }
            _ => {}
        }
    }

    pub(crate) fn devices(&self) -> Vec<AudioDevice> {
        let mut devices = self.output_devices();
        devices.extend(self.input_devices());
        devices
    }

    pub(crate) fn output_devices(&self) -> Vec<AudioDevice> {
        self.devices_for_kind(AudioDeviceKind::Output)
    }

    pub(crate) fn input_devices(&self) -> Vec<AudioDevice> {
        self.devices_for_kind(AudioDeviceKind::Input)
    }

    fn devices_for_kind(&self, kind: AudioDeviceKind) -> Vec<AudioDevice> {
        let default_name = match kind {
            AudioDeviceKind::Input => self.default_input_name.as_deref(),
            AudioDeviceKind::Output => self.default_output_name.as_deref(),
        };

        let mut nodes = self
            .nodes
            .values()
            .filter(|node| node.kind == kind)
            .cloned()
            .collect::<Vec<_>>();

        nodes.sort_by(|left, right| {
            let left_is_default = default_name
                .map(|value| value == left.lookup_name())
                .unwrap_or(false);
            let right_is_default = default_name
                .map(|value| value == right.lookup_name())
                .unwrap_or(false);

            right_is_default
                .cmp(&left_is_default)
                .then_with(|| right.priority_session.cmp(&left.priority_session))
                .then_with(|| left.display_name.cmp(&right.display_name))
        });

        nodes.into_iter()
            .map(|node| node.into_audio_device(default_name))
            .collect()
    }

    pub(crate) fn default_output_device(&self) -> Option<AudioDevice> {
        self.resolve_default_device(AudioDeviceKind::Output)
    }

    pub(crate) fn default_input_device(&self) -> Option<AudioDevice> {
        self.resolve_default_device(AudioDeviceKind::Input)
    }

    pub(crate) fn state(&self) -> AudioState {
        let output_node = self.default_node(AudioEndpoint::Output);
        let input_node = self.default_node(AudioEndpoint::Input);

        AudioState {
            output_volume: output_node.map(RegistryAudioNode::normalized_volume).unwrap_or(1.0),
            input_volume: input_node.map(RegistryAudioNode::normalized_volume).unwrap_or(1.0),
            output_muted: output_node.map(|node| node.muted).unwrap_or(false),
            input_muted: input_node.map(|node| node.muted).unwrap_or(false),
            default_output: self.default_output_device(),
            default_input: self.default_input_device(),
        }
    }

    pub(crate) fn default_node(&self, endpoint: AudioEndpoint) -> Option<&RegistryAudioNode> {
        let default_name = match endpoint {
            AudioEndpoint::Input => self.default_input_name.as_deref(),
            AudioEndpoint::Output => self.default_output_name.as_deref(),
        };

        default_name
            .and_then(|name| self.nodes.get(name))
            .or_else(|| {
                self.nodes
                    .values()
                    .filter(|node| node.kind == endpoint.kind())
                    .max_by_key(|node| node.priority_session)
            })
    }

    pub(crate) fn node_name_for_device_id(&self, device_id: &str) -> Option<String> {
        self.nodes
            .values()
            .find(|node| node.object_id.to_string() == device_id)
            .map(|node| node.lookup_name().to_string())
    }

    pub(crate) fn remove_node(&mut self, object_id: u32) {
        self.nodes.retain(|_, node| node.object_id != object_id);
    }

    fn update_node_props(&mut self, object_id: u32, props: NodeProps) {
        if let Some(node) = self
            .nodes
            .values_mut()
            .find(|node| node.object_id == object_id)
        {
            node.muted = props.mute.unwrap_or(node.muted);
            if let Some(channel_volumes) = props.channel_volumes {
                node.channel_volumes = channel_volumes;
            }
            if let Some(volume) = props.volume {
                node.volume = volume;
            }
        }
    }

    fn resolve_default_device(&self, kind: AudioDeviceKind) -> Option<AudioDevice> {
        let mut devices = self.devices_for_kind(kind);
        let explicit_default = devices.iter().find(|device| device.is_default).cloned();
        explicit_default.or_else(|| devices.drain(..).next())
    }
}

#[derive(Debug, Clone)]
pub(crate) struct RegistryAudioNode {
    pub(crate) object_id: u32,
    name: String,
    display_name: String,
    kind: AudioDeviceKind,
    priority_session: u32,
    volume: f32,
    pub(crate) channel_volumes: Vec<f32>,
    pub(crate) muted: bool,
}

impl RegistryAudioNode {
    fn from_global(global: &GlobalObject<&DictRef>) -> Option<Self> {
        let props = global.props?;
        let media_class = props.get(*pw::keys::MEDIA_CLASS)?;
        let kind = match media_class {
            "Audio/Sink" => AudioDeviceKind::Output,
            "Audio/Source" => AudioDeviceKind::Input,
            _ => return None,
        };

        let name = props
            .get(*pw::keys::NODE_NAME)
            .or_else(|| props.get(*pw::keys::OBJECT_PATH))
            .map(str::to_string)
            .unwrap_or_else(|| format!("node-{}", global.id));

        let display_name = props
            .get(*pw::keys::NODE_DESCRIPTION)
            .or_else(|| props.get(*pw::keys::NODE_NICK))
            .or_else(|| props.get(*pw::keys::NODE_NAME))
            .or_else(|| props.get(*pw::keys::DEVICE_DESCRIPTION))
            .or_else(|| props.get(*pw::keys::DEVICE_NICK))
            .or_else(|| props.get(*pw::keys::DEVICE_NAME))
            .map(str::to_string)
            .unwrap_or_else(|| name.clone());

        let priority_session = props
            .parse::<u32>(*pw::keys::PRIORITY_SESSION)
            .and_then(Result::ok)
            .unwrap_or_default();

        Some(Self {
            object_id: global.id,
            name,
            display_name,
            kind,
            priority_session,
            volume: 1.0,
            channel_volumes: Vec::new(),
            muted: false,
        })
    }

    pub(crate) fn lookup_name(&self) -> &str {
        &self.name
    }

    fn into_audio_device(self, default_name: Option<&str>) -> AudioDevice {
        AudioDevice {
            id: self.object_id.to_string(),
            name: self.display_name,
            kind: self.kind,
            is_default: default_name
                .map(|value| value == self.name.as_str())
                .unwrap_or(false),
            is_available: true,
        }
    }

    pub(crate) fn normalized_volume(&self) -> f32 {
        let linear = if self.channel_volumes.is_empty() {
            self.volume
        } else {
            self.channel_volumes.iter().copied().sum::<f32>() / self.channel_volumes.len() as f32
        };

        linear.clamp(0.0, 1.0).powf(1.0 / 3.0)
    }
}

pub(crate) fn parse_metadata_name(value: &str) -> Option<String> {
    if let Ok(json) = serde_json::from_str::<JsonValue>(value) {
        if let Some(name) = json.get("name").and_then(JsonValue::as_str) {
            return Some(name.to_string());
        }
    }

    let trimmed = value.trim().trim_matches('"');
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

#[derive(Debug, Default)]
struct NodeProps {
    volume: Option<f32>,
    channel_volumes: Option<Vec<f32>>,
    mute: Option<bool>,
}

fn parse_node_props(param: &Pod) -> AudioResult<NodeProps> {
    let bytes = unsafe {
        std::slice::from_raw_parts(
            param.as_raw_ptr().cast::<u8>(),
            param.size() as usize + std::mem::size_of::<pw::spa::sys::spa_pod>(),
        )
    };
    let (_, value) = PodDeserializer::deserialize_from::<Value>(bytes).map_err(|error| {
        AudioError::ParseFailed {
            message: format!("{error:?}"),
        }
    })?;

    let Value::Object(object) = value else {
        return Err(AudioError::ParseFailed {
            message: "node props payload was not an object".to_string(),
        });
    };

    let mut props = NodeProps::default();

    for property in object.properties {
        match (property.key, property.value) {
            (key, Value::Bool(value)) if key == pw::spa::sys::SPA_PROP_mute => {
                props.mute = Some(value);
            }
            (key, Value::Float(value)) if key == pw::spa::sys::SPA_PROP_volume => {
                props.volume = Some(value);
            }
            (key, Value::ValueArray(ValueArray::Float(values)))
                if key == pw::spa::sys::SPA_PROP_channelVolumes =>
            {
                props.channel_volumes = Some(values);
            }
            _ => {}
        }
    }

    Ok(props)
}

trait EndpointKind {
    fn kind(self) -> AudioDeviceKind;
}

impl EndpointKind for AudioEndpoint {
    fn kind(self) -> AudioDeviceKind {
        match self {
            AudioEndpoint::Input => AudioDeviceKind::Input,
            AudioEndpoint::Output => AudioDeviceKind::Output,
        }
    }
}
