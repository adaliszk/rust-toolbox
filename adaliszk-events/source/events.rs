// SPDX-FileCopyrightText: 2026, Ádám Liszkai and Contributors
// SPDX-License-Identifier: MPL-2.0

use crate::Container;
use async_trait::async_trait;
use std::any::{Any, TypeId};

/// Re-export of [`adaliszk-prelude`](https://crates.io/crates/adaliszk-prelude)'s boxed,
/// thread-safe error, returned by event listeners.
pub use adaliszk_prelude::AsyncError;

/// The result an event listener returns: `Ok` on success, or any [`AsyncError`].
///
/// A plain listener returns `EventResult` (the `()` default). A listener answering
/// [`gather`](crate::EventDispatcher::gather) returns `EventResult<Vec<Reply>>` with a
/// user-declared reply type, usually an enum carrying payload.
pub type EventResult<REPLY = ()> = Result<REPLY, AsyncError>;

#[doc(hidden)] // Type-erased listener replies, carried between the macro and `gather`
pub type Outcomes = Vec<Box<dyn Any + Send>>;

#[doc(hidden)] // Lifts a listener's return value into the erased reply list
pub trait IntoOutcomes
{
    fn into_outcomes(self) -> Outcomes;
}

impl IntoOutcomes for ()
{
    fn into_outcomes(self) -> Outcomes
    {
        Vec::new()
    }
}

impl<REPLY: Any + Send> IntoOutcomes for Vec<REPLY>
{
    fn into_outcomes(self) -> Outcomes
    {
        self.into_iter()
            .map(|reply| Box::new(reply) as Box<dyn Any + Send>)
            .collect()
    }
}

/// A type that can be dispatched to its listeners.
///
/// The [`event`](crate::event) macro implements this for each marked struct.
pub trait Dispatchable: Clone + Send + Sync + 'static {}

#[doc(hidden)] // This is internal between the macro and the package
#[async_trait]
pub trait EventRegistration: Send + Sync
{
    fn event(&self) -> TypeId;
    fn tag(&self) -> Option<&'static str>
    {
        None
    }
    fn subscribe(&'static self, bus: &mut crate::EventDispatcher);
    async fn resolve(&self, container: &Container) -> EventResult<Outcomes>;
}

inventory::collect!(&'static dyn EventRegistration);
