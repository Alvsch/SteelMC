pub mod player;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    PlayerJoin,
    PlayerLeave,
}

pub trait PluginEvent: Send + Sync + 'static {
    const KIND: EventKind;
}
