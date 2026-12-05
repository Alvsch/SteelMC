use std::sync::Arc;

use glam::DVec3;
use steel_plugin_core::EventKind;
use steel_registry::{item_stack::ItemStack, items::item::BlockHitResult};
use steel_utils::types::{GameType, InteractionHand};
use text_components::TextComponent;

use crate::{
    entity::Entity,
    level_data::RespawnData,
    player::Player,
    plugin_api::{Cancellable, event::PluginEvent},
    world::World,
};

const BLOCK_HIT_LOCATION_LIMIT: f64 = 1.000_000_1;

#[derive(Clone)]
pub struct PlayerJoinEvent {
    pub(crate) player: Arc<Player>,
    pub disconnect: Option<TextComponent>,
}

impl PlayerJoinEvent {
    #[must_use]
    pub const fn player(&self) -> &Arc<Player> {
        &self.player
    }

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

impl Cancellable for PlayerJoinEvent {
    fn is_cancelled(&self) -> bool {
        self.disconnect.is_some()
    }
}

#[derive(Clone)]
pub struct PlayerLoadedEvent {
    pub(crate) player: Arc<Player>,
}

impl PlayerLoadedEvent {
    #[must_use]
    pub const fn player(&self) -> &Arc<Player> {
        &self.player
    }

    #[must_use]
    pub fn new(player: &Arc<Player>) -> Self {
        Self {
            player: Arc::clone(player),
        }
    }
}

impl PluginEvent for PlayerLoadedEvent {
    fn kind(&self) -> EventKind {
        EventKind::PlayerLoaded
    }
}

#[derive(Clone)]
pub struct PlayerLeaveEvent {
    pub(crate) player: Arc<Player>,
    pub leave_message: Option<TextComponent>,
}

impl PlayerLeaveEvent {
    #[must_use]
    pub const fn player(&self) -> &Arc<Player> {
        &self.player
    }

    #[must_use]
    pub fn new(player: &Arc<Player>) -> Self {
        Self {
            player: Arc::clone(player),
            leave_message: None,
        }
    }
}

impl PluginEvent for PlayerLeaveEvent {
    fn kind(&self) -> EventKind {
        EventKind::PlayerLeave
    }
}

pub struct PlayerChatEvent {
    pub(crate) player: Arc<Player>,
    pub message: String,
    pub cancelled: bool,
}

impl PlayerChatEvent {
    #[must_use]
    pub const fn player(&self) -> &Arc<Player> {
        &self.player
    }

    pub(crate) fn dispatch(player: Arc<Player>, message: String) -> Option<Self> {
        let mut event = Self {
            player,
            message,
            cancelled: false,
        };
        (!crate::plugin_api::fire_cancellable(&mut event)).then_some(event)
    }
}

impl PluginEvent for PlayerChatEvent {
    fn kind(&self) -> EventKind {
        EventKind::PlayerChat
    }
}

impl Cancellable for PlayerChatEvent {
    fn is_cancelled(&self) -> bool {
        self.cancelled
    }
}

pub struct PlayerMoveEvent {
    pub(crate) player: Arc<Player>,
    pub(crate) from: DVec3,
    pub to: DVec3,
    pub(crate) from_rotation: (f32, f32),
    pub to_rotation: (f32, f32),
    pub cancelled: bool,
}

impl PlayerMoveEvent {
    #[must_use]
    pub const fn player(&self) -> &Arc<Player> {
        &self.player
    }

    #[must_use]
    pub const fn from(&self) -> DVec3 {
        self.from
    }

    #[must_use]
    pub const fn starting_rotation(&self) -> (f32, f32) {
        self.from_rotation
    }

    pub(crate) fn dispatch(
        player: Arc<Player>,
        from: DVec3,
        to: DVec3,
        from_rotation: (f32, f32),
        to_rotation: (f32, f32),
    ) -> Option<Self> {
        let mut event = Self {
            player,
            from,
            to,
            from_rotation,
            to_rotation,
            cancelled: false,
        };
        (!crate::plugin_api::fire_cancellable(&mut event)).then_some(event)
    }
}

impl PluginEvent for PlayerMoveEvent {
    fn kind(&self) -> EventKind {
        EventKind::PlayerMove
    }
}

impl Cancellable for PlayerMoveEvent {
    fn is_cancelled(&self) -> bool {
        self.cancelled
    }
}

pub struct PlayerTeleportEvent {
    pub(crate) player: Arc<Player>,
    pub(crate) from: DVec3,
    pub to: DVec3,
    pub(crate) from_rotation: (f32, f32),
    pub to_rotation: (f32, f32),
    pub cancelled: bool,
}

impl PlayerTeleportEvent {
    #[must_use]
    pub const fn player(&self) -> &Arc<Player> {
        &self.player
    }

    #[must_use]
    pub const fn from(&self) -> DVec3 {
        self.from
    }

    #[must_use]
    pub const fn starting_rotation(&self) -> (f32, f32) {
        self.from_rotation
    }

    pub(crate) fn dispatch(
        player: Arc<Player>,
        from: DVec3,
        to: DVec3,
        from_rotation: (f32, f32),
        to_rotation: (f32, f32),
    ) -> Option<Self> {
        let mut event = Self {
            player,
            from,
            to,
            from_rotation,
            to_rotation,
            cancelled: false,
        };
        (!crate::plugin_api::fire_cancellable(&mut event)).then_some(event)
    }
}

impl PluginEvent for PlayerTeleportEvent {
    fn kind(&self) -> EventKind {
        EventKind::PlayerTeleport
    }
}

impl Cancellable for PlayerTeleportEvent {
    fn is_cancelled(&self) -> bool {
        self.cancelled
    }
}

pub struct PlayerInteractEvent {
    pub(crate) player: Arc<Player>,
    pub(crate) hand: InteractionHand,
    pub item: ItemStack,
    pub block_hit: Option<BlockHitResult>,
    pub cancelled: bool,
}

impl PlayerInteractEvent {
    #[must_use]
    pub const fn player(&self) -> &Arc<Player> {
        &self.player
    }

    #[must_use]
    pub const fn hand(&self) -> InteractionHand {
        self.hand
    }

    pub(crate) fn dispatch(
        player: Arc<Player>,
        hand: InteractionHand,
        item: ItemStack,
        block_hit: Option<BlockHitResult>,
    ) -> Option<Self> {
        let mut event = Self {
            player,
            hand,
            item,
            block_hit,
            cancelled: false,
        };
        (!crate::plugin_api::fire_cancellable(&mut event)).then_some(event)
    }

    pub(crate) fn is_valid_block_hit(&self, block_hit: &BlockHitResult) -> bool {
        let pos = block_hit.block_pos;
        let location = block_hit.location;
        let world = self.player.get_world();
        let center_x = f64::from(pos.x()) + 0.5;
        let center_y = f64::from(pos.y()) + 0.5;
        let center_z = f64::from(pos.z()) + 0.5;

        self.player.is_within_block_interaction_range(pos)
            && pos.y() < world.max_build_height()
            && (location.x - center_x).abs() < BLOCK_HIT_LOCATION_LIMIT
            && (location.y - center_y).abs() < BLOCK_HIT_LOCATION_LIMIT
            && (location.z - center_z).abs() < BLOCK_HIT_LOCATION_LIMIT
            && !self.player.is_awaiting_teleport()
            && world.may_interact(&self.player, pos)
    }
}

impl PluginEvent for PlayerInteractEvent {
    fn kind(&self) -> EventKind {
        EventKind::PlayerInteract
    }
}

impl Cancellable for PlayerInteractEvent {
    fn is_cancelled(&self) -> bool {
        self.cancelled
    }
}

pub struct PlayerInteractEntityEvent {
    pub(crate) player: Arc<Player>,
    pub entity: Arc<dyn Entity>,
    pub(crate) hand: InteractionHand,
    pub item: ItemStack,
    pub cancelled: bool,
}

impl PlayerInteractEntityEvent {
    #[must_use]
    pub const fn player(&self) -> &Arc<Player> {
        &self.player
    }

    #[must_use]
    pub const fn hand(&self) -> InteractionHand {
        self.hand
    }

    pub(crate) fn dispatch(
        player: Arc<Player>,
        entity: Arc<dyn Entity>,
        hand: InteractionHand,
        item: ItemStack,
    ) -> Option<Self> {
        let mut event = Self {
            player,
            entity,
            hand,
            item,
            cancelled: false,
        };
        (!crate::plugin_api::fire_cancellable(&mut event)).then_some(event)
    }
}

impl PluginEvent for PlayerInteractEntityEvent {
    fn kind(&self) -> EventKind {
        EventKind::PlayerInteractEntity
    }
}

impl Cancellable for PlayerInteractEntityEvent {
    fn is_cancelled(&self) -> bool {
        self.cancelled
    }
}

pub struct PlayerDeathEvent {
    pub(crate) player: Arc<Player>,
    pub death_message: Option<TextComponent>,
    pub keep_inventory: bool,
    pub drops: Vec<ItemStack>,
    pub dropped_experience: i32,
}

impl PlayerDeathEvent {
    #[must_use]
    pub const fn player(&self) -> &Arc<Player> {
        &self.player
    }
}

impl PluginEvent for PlayerDeathEvent {
    fn kind(&self) -> EventKind {
        EventKind::PlayerDeath
    }
}

pub struct PlayerRespawnEvent {
    pub(crate) player: Arc<Player>,
    pub(crate) world: Arc<World>,
    pub respawn_data: RespawnData,
    pub(crate) forced: bool,
}

impl PlayerRespawnEvent {
    #[must_use]
    pub const fn player(&self) -> &Arc<Player> {
        &self.player
    }

    #[must_use]
    pub const fn world(&self) -> &Arc<World> {
        &self.world
    }

    #[must_use]
    pub const fn forced(&self) -> bool {
        self.forced
    }
}

impl PluginEvent for PlayerRespawnEvent {
    fn kind(&self) -> EventKind {
        EventKind::PlayerRespawn
    }
}

pub struct PlayerGamemodeChangeEvent {
    pub(crate) player: Arc<Player>,
    pub(crate) from: GameType,
    pub to: GameType,
    pub cancelled: bool,
}

impl PlayerGamemodeChangeEvent {
    #[must_use]
    pub const fn player(&self) -> &Arc<Player> {
        &self.player
    }

    #[must_use]
    pub const fn from(&self) -> GameType {
        self.from
    }

    pub(crate) fn dispatch(player: Arc<Player>, from: GameType, to: GameType) -> Option<Self> {
        let mut event = Self {
            player,
            from,
            to,
            cancelled: false,
        };
        (!crate::plugin_api::fire_cancellable(&mut event)).then_some(event)
    }
}

impl PluginEvent for PlayerGamemodeChangeEvent {
    fn kind(&self) -> EventKind {
        EventKind::PlayerGamemodeChange
    }
}

impl Cancellable for PlayerGamemodeChangeEvent {
    fn is_cancelled(&self) -> bool {
        self.cancelled
    }
}
