//! plugin related modifications to steel
use std::sync::{Arc, OnceLock};

use crate::player::Player;

static PLUGIN_API: OnceLock<flume::Sender<PluginApi>> = OnceLock::new();

pub(crate) fn send(event: PluginApi) {
    if let Some(plugin_api) = PLUGIN_API.get() {
        if let Err(err) = plugin_api.send(event) {
            tracing::warn!("channel is disconnected: {err}");
        }
    }
}

/// Events emitted by the core server for plugins.
#[expect(missing_docs, reason = "variant names are self-explanatory")]
#[derive(Clone)]
pub enum PluginApi {
    PlayerJoinEvent(Arc<Player>),
    PlayerLeaveEvent(Arc<Player>),
}

/// Initialize the plugin api and get a receiver to all plugin api events
///
/// # Panics
/// Panics if the plugin api is already initialized
pub fn init_api() -> flume::Receiver<PluginApi> {
    let (tx, rx) = flume::bounded(16);
    PLUGIN_API
        .set(tx)
        .expect("plugin api can only be initialized once");
    rx
}
