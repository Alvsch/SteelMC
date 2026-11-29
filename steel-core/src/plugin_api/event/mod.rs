use steel_plugin_core::EventKind;

pub mod player;

pub trait PluginEvent: Send + Sync + 'static {
    fn kind(&self) -> EventKind;
}
