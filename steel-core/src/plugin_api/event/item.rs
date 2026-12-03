use std::sync::Arc;

use steel_plugin_core::EventKind;
use steel_registry::item_stack::ItemStack;

use crate::{
    player::Player,
    plugin_api::{Cancellable, event::PluginEvent},
};

pub struct ItemDropEvent {
    pub(crate) player: Arc<Player>,
    pub item: ItemStack,
    pub cancelled: bool,
}

impl ItemDropEvent {
    #[must_use]
    pub const fn player(&self) -> &Arc<Player> {
        &self.player
    }

    pub(crate) fn dispatch(player: Arc<Player>, item: ItemStack) -> Option<Self> {
        let mut event = Self {
            player,
            item,
            cancelled: false,
        };
        (!crate::plugin_api::fire_cancellable(&mut event)).then_some(event)
    }
}

impl PluginEvent for ItemDropEvent {
    fn kind(&self) -> EventKind {
        EventKind::ItemDrop
    }
}

impl Cancellable for ItemDropEvent {
    fn is_cancelled(&self) -> bool {
        self.cancelled
    }
}

pub struct CraftItemEvent {
    pub(crate) player: Arc<Player>,
    pub(crate) recipe: steel_utils::Identifier,
    pub item: ItemStack,
    pub cancelled: bool,
}

impl CraftItemEvent {
    #[must_use]
    pub const fn player(&self) -> &Arc<Player> {
        &self.player
    }

    #[must_use]
    pub const fn recipe(&self) -> &steel_utils::Identifier {
        &self.recipe
    }
}

impl PluginEvent for CraftItemEvent {
    fn kind(&self) -> EventKind {
        EventKind::CraftItem
    }
}

impl Cancellable for CraftItemEvent {
    fn is_cancelled(&self) -> bool {
        self.cancelled
    }
}
