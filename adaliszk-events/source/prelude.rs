// SPDX-FileCopyrightText: 2026, Ádám Liszkai and Contributors
// SPDX-License-Identifier: MPL-2.0

use crate::{Container, Dispatchable, EventRegistration, EventResult};
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::broadcast;

type Listeners = HashMap<TypeId, Vec<&'static dyn EventRegistration>>;

/// The broadcast bus connecting emitted events to their listeners; built by
/// [`resolve_events`].
///
/// Every `#[listen]` handler collected by `inventory` gets a [`tokio::sync::broadcast`]
/// receiver on its event's channel, processed on the tokio runtime. [`emit`](Self::emit) is
/// fire-and-forget: it broadcasts the event and returns immediately; listener failures are
/// reported to stderr, not to the emitter.
///
/// Cloning is cheap and shares the channels: an event emitted through any clone reaches the
/// same listeners. Dropping the last clone closes the channels, which ends the subscriber
/// loops.
#[derive(Clone)]
pub struct EventDispatcher
{
    channels: Arc<Container>,
    listeners: Arc<Listeners>,
    capacity: usize,
}

/// Wire up the event dispatcher with every registered listener subscribed.
///
/// Must be called within a tokio runtime, as the subscriber loops run on it. Each event type
/// gets one broadcast channel with a capacity of 16 pending events; a listener that falls
/// further behind skips the lagged events ([`broadcast`] semantics). Use
/// [`resolve_events_with_capacity`] to size the buffer differently.
///
/// # Usage
///
/// ```rust
/// use adaliszk_events::{event, listen, resolve_events, EventResult};
///
/// #[event] // <- derives Resolvable and Clone, and implements Dispatchable
/// struct MessageArrived
/// {
///     message: String,
/// }
///
/// /// Reacts to every arrived message
/// #[listen(event = MessageArrived)]
/// async fn on_message_arrived(event: &MessageArrived) -> EventResult
/// {
///     println!("{}", event.message);
///     Ok(())
/// }
///
/// #[tokio::main]
/// async fn main()
/// {
///     let events = resolve_events();
///
///     let receivers = events.emit(MessageArrived { message: "Example".to_owned() });
///     assert_eq!(receivers, 1, "one listener got the event");
/// }
/// ```
pub fn resolve_events() -> EventDispatcher
{
    resolve_events_with_capacity(DEFAULT_CAPACITY)
}

/// [`resolve_events`] with a custom per-channel capacity of pending events.
pub fn resolve_events_with_capacity(capacity: usize) -> EventDispatcher
{
    subscribe_listeners(capacity, &[])
}

/// [`resolve_events`] with the given tag groups enabled.
///
/// An untagged listener always subscribes; a listener registered with
/// `#[listen(event = ..., tag = "...")]` subscribes only when its tag is in `tags`. Tags
/// behave as opt-in groups, so [`resolve_events`] (an empty tag set) wires the untagged
/// listeners only.
///
/// # Usage
///
/// ```rust
/// use adaliszk_events::{event, listen, resolve_events, resolve_events_with_tags, EventResult};
///
/// #[event]
/// struct Measured
/// {
///     value: u64,
/// }
///
/// /// Ships measurements; wanted only when telemetry is enabled
/// #[listen(event = Measured, tag = "telemetry")]
/// async fn on_measured(event: &Measured) -> EventResult
/// {
///     Ok(())
/// }
///
/// #[tokio::main]
/// async fn main()
/// {
///     let silent = resolve_events();
///     assert_eq!(silent.emit(Measured { value: 1 }), 0, "tagged listeners are opt-in");
///
///     let telemetry = resolve_events_with_tags(&["telemetry"]);
///     assert_eq!(telemetry.emit(Measured { value: 1 }), 1);
/// }
/// ```
pub fn resolve_events_with_tags(tags: &[&str]) -> EventDispatcher
{
    subscribe_listeners(DEFAULT_CAPACITY, tags)
}

const DEFAULT_CAPACITY: usize = 512;

fn subscribe_listeners(capacity: usize, tags: &[&str]) -> EventDispatcher
{
    let mut dispatcher = EventDispatcher {
        channels: Arc::new(Container::default()),
        listeners: Arc::new(Listeners::default()),
        capacity,
    };
    for listener in inventory::iter::<&'static dyn EventRegistration> {
        if listener.tag().is_none_or(|tag| tags.contains(&tag)) {
            listener.subscribe(&mut dispatcher);
        }
    }
    dispatcher
}

impl EventDispatcher
{
    /// Broadcast an event to its listeners, returning how many received it.
    ///
    /// Fire-and-forget: the listeners process the event on the tokio runtime while the caller
    /// moves on. Returns `0` when no listener is registered for the event type.
    pub fn emit<EVENT: Dispatchable>(&self, event: EVENT) -> usize
    {
        self.channels
            .borrow::<broadcast::Sender<EVENT>>()
            .map(|sender| sender.send(event).unwrap_or(0))
            .unwrap_or(0)
    }

    /// Dispatch an event directly to its listeners and await their replies.
    ///
    /// The listeners run one after another in subscription order, outside the broadcast
    /// channels. Every reply of type `REPLY` is collected (a listener may return several,
    /// or none when it returns the plain `EventResult`); replies of any other type are
    /// dropped silently, so the caller names the type it expects.
    ///
    /// # Usage
    ///
    /// ```rust
    /// use adaliszk_events::{event, listen, resolve_events, EventResult};
    ///
    /// #[event]
    /// struct Ping
    /// {
    ///     payload: u64,
    /// }
    ///
    /// enum Reply // <- declared by the application, any Send type works
    /// {
    ///     Pong(u64),
    /// }
    ///
    /// /// Answers every ping with its payload
    /// #[listen(event = Ping)]
    /// async fn on_ping(event: &Ping) -> EventResult<Vec<Reply>>
    /// {
    ///     Ok(vec![Reply::Pong(event.payload)])
    /// }
    ///
    /// #[tokio::main]
    /// async fn main() -> EventResult
    /// {
    ///     let events = resolve_events();
    ///
    ///     let replies: Vec<Reply> = events.gather(Ping { payload: 7 }).await?;
    ///     assert!(matches!(replies[..], [Reply::Pong(7)]));
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns the first listener error, dropping the replies gathered so far.
    pub async fn gather<REPLY, EVENT>(&self, event: EVENT) -> EventResult<Vec<REPLY>>
    where
        REPLY: Any + Send,
        EVENT: Dispatchable,
    {
        let mut container = Container::default();
        container.bind(event);

        let mut replies = Vec::new();
        for listener in self.listeners.get(&TypeId::of::<EVENT>()).into_iter().flatten() {
            for outcome in listener.resolve(&container).await? {
                if let Ok(reply) = outcome.downcast::<REPLY>() {
                    replies.push(*reply);
                }
            }
        }
        Ok(replies)
    }

    #[doc(hidden)] // Called by the macro-generated `EventRegistration::subscribe` only
    pub fn attach<EVENT: Dispatchable>(&mut self, listener: &'static dyn EventRegistration)
    {
        // Wiring happens inside `subscribe_listeners`, before any clone exists, so the
        // shared container is still uniquely owned and stays mutable here:
        let channels = Arc::get_mut(&mut self.channels)
            .expect("attach must run during resolve_events, before the dispatcher is cloned");
        Arc::get_mut(&mut self.listeners)
            .expect("attach must run during resolve_events, before the dispatcher is cloned")
            .entry(TypeId::of::<EVENT>())
            .or_default()
            .push(listener);

        let sender = match channels.borrow::<broadcast::Sender<EVENT>>() {
            Some(sender) => sender.clone(),
            None => {
                let (sender, _) = broadcast::channel::<EVENT>(self.capacity);
                channels.bind(sender.clone());
                sender
            }
        };

        let mut receiver = sender.subscribe();
        tokio::spawn(async move {
            loop {
                match receiver.recv().await {
                    Ok(event) => {
                        let mut container = Container::default();
                        container.bind(event);
                        if let Err(error) = listener.resolve(&container).await {
                            eprintln!("[adaliszk-events] listener failed: {error}");
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        });
    }
}
