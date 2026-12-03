use steel_plugin_core::EventKind;

pub mod block;
pub mod inventory;
pub mod item;
pub mod player;

pub trait PluginEvent: Send + Sync + 'static {
    fn kind(&self) -> EventKind;
}
