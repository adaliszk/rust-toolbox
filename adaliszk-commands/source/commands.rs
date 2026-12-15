// SPDX-FileCopyrightText: 2026, Ádám "AdaLiszk" Liszkai
// SPDX-License-Identifier: MIT

use crate::Container;
use async_trait::async_trait;

/// Re-export of [`adaliszk-prelude`](https://crates.io/crates/adaliszk-prelude)'s boxed,
/// thread-safe error, returned by command handlers.
pub use adaliszk_prelude::AsyncError;

/// The result a command handler returns: `Ok(())` on success, or any [`AsyncError`].
pub type CommandResult = Result<(), AsyncError>;

/// A command collected by [`inventory`], resolved from a [`Container`].
///
/// The [`command`](crate::command) macro implements this for each registered function.
#[async_trait]
pub trait CommandRegistration: Send + Sync
{
    /// The command's name: its inventory and dispatch key.
    fn name(&self) -> &'static str;

    /// The command's one-line description, from its first `///` line or `about = "..."`.
    fn about(&self) -> Option<&'static str>;

    /// The command's opt-in group from `tag = "..."`: `None` always resolves, `Some(tag)`
    /// only when the resolver enables the tag; see [`resolve_commands_with_tags`](crate::resolve_commands_with_tags).
    fn tag(&self) -> Option<&'static str>
    {
        None
    }

    /// Whether `#[command(default = true)]` marked this the fallback command, run when no
    /// other command name is given.
    fn default(&self) -> bool
    {
        false
    }

    /// Resolve the handler's parameters from `container` by type, then run it.
    ///
    /// Returns an error if a parameter's dependency is not bound in the container.
    async fn resolve(&self, container: &Container) -> CommandResult;
}

inventory::collect!(&'static dyn CommandRegistration);
