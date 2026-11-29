//! plugin related modifications to steel

#[expect(missing_docs, reason = "im lazy")]
pub mod event;

use std::{
    any::Any,
    sync::{Arc, OnceLock},
};

use steel_plugin_core::EventKind;

use crate::plugin_api::event::PluginEvent;

pub use text_components;

static HOST: OnceLock<Arc<dyn PluginHost>> = OnceLock::new();

/// Install the plugin runtime. Call once at startup.
///
/// # Panics
/// If a host is already installed.
pub fn install_host(host: Arc<dyn PluginHost>) {
    assert!(HOST.set(host).is_ok(), "a plugin host is already installed");
}

/// A runtime that plugins are loaded into and that receives server events.
pub trait PluginHost: Send + Sync + 'static {
    /// Returns whether any plugin is subscribed to events of `kind`.
    fn subscribed(&self, kind: EventKind) -> bool;

    /// Delivers `event` to the plugins subscribed to `kind` and returns it,
    /// possibly modified.
    fn dispatch_event(&self, kind: EventKind, event: Box<dyn Any + Send>) -> Box<dyn Any + Send>;
}

/// An event whose default action a handler can prevent.
pub trait Cancellable {
    /// Returns `true` if a handler has cancelled this event.
    fn is_cancelled(&self) -> bool;
}

pub(crate) fn fire<E: PluginEvent>(event: E) -> E {
    let Some(host) = HOST.get().filter(|h| h.subscribed(event.kind())) else {
        return event;
    };
    *host
        .dispatch_event(event.kind(), Box::new(event))
        .downcast::<E>()
        .expect("host returned a different event type than it was given")
}

#[expect(unused, reason = "will be used when more events exist")]
pub(crate) fn fire_cancellable<E: PluginEvent + Cancellable>(event: E) -> Option<E> {
    let event = fire(event);
    (!event.is_cancelled()).then_some(event)
}
