use std::sync::Arc;

use steel_plugin_core::EventKind;
use text_components::TextComponent;

use crate::{player::Player, plugin_api::event::PluginEvent};

#[derive(Clone)]
pub struct PlayerJoinEvent {
    pub player: Arc<Player>,
    pub disconnect: Option<TextComponent>,
}

impl PlayerJoinEvent {
    #[must_use]
    pub fn new(player: &Arc<Player>) -> Self {
        Self {
            player: Arc::clone(player),
            disconnect: None,
        }
    }
}

impl PluginEvent for PlayerJoinEvent {
    fn kind(&self) -> EventKind {
        EventKind::PlayerJoin
    }
}

#[derive(Clone)]
pub struct PlayerLeaveEvent {
    pub player: Arc<Player>,
}

impl PlayerLeaveEvent {
    #[must_use]
    pub fn new(player: &Arc<Player>) -> Self {
        Self {
            player: Arc::clone(player),
        }
    }
}

impl PluginEvent for PlayerLeaveEvent {
    fn kind(&self) -> EventKind {
        EventKind::PlayerLeave
    }
}
