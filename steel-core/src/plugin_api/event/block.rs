use std::sync::Arc;

use steel_plugin_core::EventKind;
use steel_registry::item_stack::ItemStack;
use steel_utils::{BlockPos, BlockStateId};

use crate::{
    player::Player,
    plugin_api::{Cancellable, event::PluginEvent},
};

pub struct BlockBreakEvent {
    pub(crate) player: Arc<Player>,
    pub(crate) pos: BlockPos,
    pub(crate) state: BlockStateId,
    pub drop_items: bool,
    pub cancelled: bool,
}

impl BlockBreakEvent {
    #[must_use]
    pub const fn player(&self) -> &Arc<Player> {
        &self.player
    }

    #[must_use]
    pub const fn pos(&self) -> BlockPos {
        self.pos
    }

    #[must_use]
    pub const fn state(&self) -> BlockStateId {
        self.state
    }

    pub(crate) fn dispatch(
        player: Arc<Player>,
        pos: BlockPos,
        state: BlockStateId,
    ) -> Option<Self> {
        let mut event = Self {
            player,
            pos,
            state,
            drop_items: true,
            cancelled: false,
        };
        (!crate::plugin_api::fire_cancellable(&mut event)).then_some(event)
    }
}

impl PluginEvent for BlockBreakEvent {
    fn kind(&self) -> EventKind {
        EventKind::BlockBreak
    }
}

impl Cancellable for BlockBreakEvent {
    fn is_cancelled(&self) -> bool {
        self.cancelled
    }
}

pub struct BlockPlaceEvent {
    pub(crate) player: Arc<Player>,
    pub(crate) pos: BlockPos,
    pub(crate) state: BlockStateId,
    pub(crate) against: BlockPos,
    pub item: ItemStack,
    pub cancelled: bool,
}

impl BlockPlaceEvent {
    #[must_use]
    pub const fn player(&self) -> &Arc<Player> {
        &self.player
    }

    #[must_use]
    pub const fn pos(&self) -> BlockPos {
        self.pos
    }

    #[must_use]
    pub const fn state(&self) -> BlockStateId {
        self.state
    }

    #[must_use]
    pub const fn against(&self) -> BlockPos {
        self.against
    }
}

impl PluginEvent for BlockPlaceEvent {
    fn kind(&self) -> EventKind {
        EventKind::BlockPlace
    }
}

impl Cancellable for BlockPlaceEvent {
    fn is_cancelled(&self) -> bool {
        self.cancelled
    }
}
