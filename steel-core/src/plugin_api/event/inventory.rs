use std::sync::Arc;

use steel_plugin_core::EventKind;

use crate::{
    inventory::click::Click,
    player::Player,
    plugin_api::{Cancellable, event::PluginEvent},
};

pub struct InventoryClickEvent {
    pub(crate) player: Arc<Player>,
    pub(crate) container_id: u8,
    pub click: Click,
    pub cancelled: bool,
}

impl InventoryClickEvent {
    #[must_use]
    pub const fn player(&self) -> &Arc<Player> {
        &self.player
    }

    #[must_use]
    pub const fn container_id(&self) -> u8 {
        self.container_id
    }

    pub(crate) fn dispatch(player: Arc<Player>, container_id: u8, click: Click) -> Option<Self> {
        let mut event = Self {
            player,
            container_id,
            click,
            cancelled: false,
        };
        (!crate::plugin_api::fire_cancellable(&mut event)).then_some(event)
    }
}

impl PluginEvent for InventoryClickEvent {
    fn kind(&self) -> EventKind {
        EventKind::InventoryClick
    }
}

impl Cancellable for InventoryClickEvent {
    fn is_cancelled(&self) -> bool {
        self.cancelled
    }
}

pub struct InventoryOpenEvent {
    pub(crate) player: Arc<Player>,
    pub(crate) container_id: u8,
    pub cancelled: bool,
}

impl InventoryOpenEvent {
    #[must_use]
    pub const fn player(&self) -> &Arc<Player> {
        &self.player
    }

    #[must_use]
    pub const fn container_id(&self) -> u8 {
        self.container_id
    }

    pub(crate) fn dispatch(player: Arc<Player>, container_id: u8) -> Option<Self> {
        let mut event = Self {
            player,
            container_id,
            cancelled: false,
        };
        (!crate::plugin_api::fire_cancellable(&mut event)).then_some(event)
    }
}

impl PluginEvent for InventoryOpenEvent {
    fn kind(&self) -> EventKind {
        EventKind::InventoryOpen
    }
}

impl Cancellable for InventoryOpenEvent {
    fn is_cancelled(&self) -> bool {
        self.cancelled
    }
}

pub struct InventoryCloseEvent {
    pub(crate) player: Arc<Player>,
    pub(crate) container_id: u8,
}

impl InventoryCloseEvent {
    #[must_use]
    pub const fn player(&self) -> &Arc<Player> {
        &self.player
    }

    #[must_use]
    pub const fn container_id(&self) -> u8 {
        self.container_id
    }

    pub(crate) fn dispatch(player: Arc<Player>, container_id: u8) -> Self {
        let mut event = Self {
            player,
            container_id,
        };
        crate::plugin_api::fire(&mut event);
        event
    }
}

impl PluginEvent for InventoryCloseEvent {
    fn kind(&self) -> EventKind {
        EventKind::InventoryClose
    }
}
