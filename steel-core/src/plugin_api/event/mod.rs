pub mod player;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    PlayerJoin,
    PlayerLeave,
}

pub trait PluginEvent: Send + Sync + 'static {
    fn kind(&self) -> EventKind;
}
